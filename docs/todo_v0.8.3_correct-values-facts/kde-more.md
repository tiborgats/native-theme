# KDE, what kde.md did not hold: shadows, the segmented control, marks, animation, placement, scrolling

Read 2026-12-14, for 0.8.3. It adds to [kde.md](kde.md) and repeats none of its values; a row that confirms or
contradicts one names it.

**Versions.** The newest stable tag of each repository that day, from `git ls-remote --tags` on the GitHub mirrors:
breeze, kwin, plasma-integration v6.8.4; kirigami, qqc2-desktop-style, kcolorscheme, kwidgetsaddons,
frameworkintegration, breeze-icons, ktexteditor, syntax-highlighting v6.33.0; kirigami-addons v1.16.2; qtbase and
qtdeclarative v6.12.1. Every file named below was fetched at its tag and opened. The files kde.md rests on were compared
between its pins and these tags by checksum: breeze's `breezehelper`, `breezestyle`, `breezemetrics`,
`breezeshadowhelper`, `breezeboxshadowrenderer`, `breezedecoration`, kwin's `decorationpalette` and `placement`,
`khintssettings`, `kcolorscheme.cpp`, `kcollapsiblegroupbox.cpp`, `kbusyindicatorwidget.cpp`, `units.cpp`,
`DefaultCardBackground`, `LinkButton`, `AbstractCard`, the shadow shader, and the desktop style's `Menu`, `Popup`,
`Dialog`, `SwitchIndicator`, `ScrollBar` and `DialogButtonBox` are identical. `ToolTip`, `BusyIndicator` and `ComboBox`
(6.31 to 6.33) and Kirigami's `Dialog` changed, in nothing that a row of kde.md states.

**How it was read.** Sources only: nothing was rendered or measured here. Where a number is computed, the row says so; the
arithmetic ran in a script. A source is cited by file and function (or property); its version is the one above. Units and
conventions are kde.md's; `A / B` is light / dark. "The crate" is `native-theme/src/presets/kde.rs` and its snapshots
`native-theme/tests/snapshots/kde-breeze.{light,dark}.json` on this day.

**Verdicts.** RIGHT; WRONG; UNSTATED (the source has a value, the crate none; "no field" where the model has no place for
it); NO SOURCE. The many facts are from LGPL and GPL sources: numbers, roles and formulas in own words, no code.

## 1. Shadows

### Breeze's own: menus, tooltips, combo box lists, windows

`ShadowHelper` (breezeshadowhelper.cpp) gives a shadow to every top-level `QMenu`, tooltip, combo box list
(`QComboBoxPrivateContainer`), detached dock widget and detached tool bar (`acceptWidget`). All of them get **the same**
shadow; the window manager draws it. It has two layers, and the pair has an offset of its own that moves both. The table
gives each layer's final offset (the pair's plus its own), its blur radius as the source counts it, and its opacity.

| `ShadowSize` (breezerc `[Common]`) | layer 1: y, blur, alpha | layer 2: y, blur, alpha |
|---|---|---|
| ShadowNone | none | none |
| ShadowSmall | 3, 12, 0.26 | 1, 6, 0.16 |
| ShadowMedium | 4, 16, 0.24 | 2, 8, 0.14 |
| **ShadowLarge (default, and the fallback)** | **5, 20, 0.22** | **2, 10, 0.12** |
| ShadowVeryLarge | 6, 24, 0.20 | 3, 12, 0.10 |

A window's shadow comes from the decoration (breezedecoration.cpp, `s_shadowParams`, `createShadowObject`), from the same
keys of breezerc, with stronger numbers:

| `ShadowSize` | layer 1: y, blur, alpha | layer 2: y, blur, alpha |
|---|---|---|
| ShadowSmall | 4, 16, 1.0 | 2, 8, 0.4 |
| ShadowMedium | 8, 32, 0.9 | 4, 16, 0.3 |
| **ShadowLarge (default)** | **12, 48, 0.8** | **6, 24, 0.2** |
| ShadowVeryLarge | 16, 64, 0.7 | 8, 32, 0.1 |

**The blur** (breezeboxshadowrenderer.cpp). The radius is CSS's: the standard deviation is half of it
(`calculateBlurStdDev`). The Gaussian is replaced by three box averages one after the other, in each direction: the total
reach is `max(2, floor(2.82 x sigma + 0.5))`, where 2.82 is `(3 sqrt(2 pi) / 4) x 1.5`, split into three nearly equal
boxes (`calculateBlurRadius`, `computeLobes`). Computed from the box widths, the real sigma is 9.82 for blur 20 (nominal 10), 5.15 for 10
(5), 23.16 for 48 (24), 11.83 for 24 (12).

| # | element | property | the value the source gives | source | the crate today | verdict | visible effect |
|---|---|---|---|---|---|---|---|
| K1 | `menu.panel` | shadows | two layers, x 0: **y 5, blur 20, black 0.22** and **y 2, blur 10, black 0.12**, each with a **spread of -2** (K3) | breezeshadowhelper.cpp `s_shadowParams`, `lookupShadowParams`, `shadowTiles`; breeze.kcfg `ShadowSize`, default ShadowLarge | unstated | UNSTATED | a wide soft shadow under menus. kde.md B20's menu shadow (y 2, size 8, 0.3) is Qt Quick's menu (K8), not Qt Widgets' |
| K2 | `tooltip.panel`; the list of a combo box | shadows | the same two layers | breezeshadowhelper.cpp `acceptWidget` | unstated | UNSTATED | as K1. B20's tooltip shadow is Qt Quick's (K10); qqc2's ToolTip.qml says in a comment that it only roughly follows Breeze's medium setting |
| K3 | the same | spread | **-2**: the box that casts the shadow lies 2 px inside the window's edge on each side | breezeshadowhelper.cpp `shadowTiles`, `shadowMargins` (the padding is the blur's reach less `Shadow_Overlap`); breezemetrics.h `Shadow_Overlap` 2. Computed for the default: padding 26 at the sides, 21 above, 31 below, round a blur that reaches 28 | unstated | UNSTATED | the shadow starts a little under the menu's edge |
| K4 | the same | corners of the casting box | nearly square: `renderShadow` computes the radius as a share of the box's size (2 x 5 / 57 = 0.18 for the default) but passes it where pixels are expected. The hole for the window has radius 5 | breezeboxshadowrenderer.cpp `renderShadow`; qpainter.h `drawRoundedRect` (default `Qt::AbsoluteSize`) | not applicable: CSS gives the box the part's radius plus the spread, 3 | NO SOURCE (in the model's terms) | under a blur of 10 to 20 hardly visible; the comparison with Breeze will show it at the corners as a small difference |
| K5 | the same | colour and strength | `ShadowColor` 0,0,0 and `ShadowStrength` 255 of 255, in both schemes; the strength (25 to 255) multiplies each layer's alpha | breeze.kcfg `[Common]`; breezeshadowhelper.cpp `shadowTiles` | `colors.shadow` #00000040 / #00000060, a light and a dark value of the preset's own | WRONG | Breeze does not darken the shadow in the dark scheme. A colour with one alpha cannot be read from the source: each layer has its own |
| K6 | `window.frame`, so also a Qt Widgets dialog (a window) | shadows | active: **y 12, blur 48, black 0.8** and **y 6, blur 24, black 0.2**, spread **-3**; inactive: both alphas halved | breezedecoration.cpp `s_shadowParams`, `createShadowObject`, `updateShadow` (strength 1.0 and 0.5); kdecoration/breeze.h `Shadow_Overlap` 3; breezesettingsdata.kcfg | unstated | UNSTATED | KWin draws it round a decorated window; only an application that draws its own frame needs it |
| K7 | `button.body`; `combo_box.field` | shadow | confirms D31 and B20: a ring 1 px wide in black at 0.125, the size of the visible box and one row taller, so that one row shows below it; no blur, no spread. Equal outside the box to a shadow of y 1, blur 0. Not for a flat, pressed, checked or disabled button, nor in an inactive window | breezehelper.cpp `renderButtonFrame`, `renderRoundedRectShadow`; breezehelper.h `shadowColor` | button unstated, combo box none | UNSTATED (button), WRONG (combo box) | the line under buttons |
| K8 | `slider.thumb` | shadow | a ring 1 px wide in black at 0.125, moved **1 px towards the lower right, at 45 degrees** (the path is turned by 45 degrees before it is drawn), blur 0; none while pressed; a disabled handle keeps it. As a layer: x 0.71, y 0.71 (computed: 1 px along the diagonal) | breezehelper.cpp `renderSliderHandle`, `renderEllipseShadow`; breezestyle.cpp `drawSliderComplexControl` | unstated | UNSTATED | a thin shade at the handle's lower right; not in kde.md |

A half-pixel remains open: `BoxShadowRenderer::render` centres the box on a whole pixel of an odd-sized picture, so the
shadow may lie up to half a pixel off. Only a capture can show it.

### Kirigami's: what `size` means

`ShadowedRectangle` (shadowedrectangle.cpp `updateShaderNode`, `adjustRectForShadow`; shadowedrectangle.frag; sdf.glsl) draws
no Gaussian. For an element `w x h` with the corner radius `r`, the shadow's `size` S, its offset (ox, oy) and the colour's
alpha `a`, in pixels, with `m = min(w, h)` and `o` the length of the offset:

- `d` is the distance from the edge of the same rectangle moved by the offset, negative inside;
- the corners of that rectangle are rounder than the element's: `R = r + S x 0.025 / max(2r / m, 0.05)`, so `r + S/2`
  for an element larger than 200 px with `r` = 5, less for a smaller one;
- the transition is `T = S x (1 + 2 (S + o) / m)` wide, **half of it inside the edge, half outside**;
- the alpha at `d` is `a x (1 - s)` with `t = clamp(d / T + 1/2, 0, 1)` and `s = 3t^2 - 2t^3`: a cubic **smooth step**,
  neither Gaussian nor linear. At the edge itself it is `a / 2`.

The shader's own arithmetic was recomputed beside these formulas at 20,000 random points: they agree to 1.2e-14.

Consequences, computed. (1) A smooth step of width T has the variance of a Gaussian of sigma `T / sqrt(20)`, so it looks like a CSS
blur of **0.45 T**, not S: size 8 about 3.6, 10 about 4.5, 16 about 7.2, 18 about 8.0, for a large element. (2) The best
single Gaussian differs from it by 2.0 % of the alpha: 1.6 steps of 255 at alpha 0.3, 1.0 at 0.2, 0.3 at 0.05. (3) The width depends on the element: the popup of 300 x 200 has T = 8.96 for S = 8,
but a tooltip 30 px high has T = 37.3 for S = 16. One fixed CSS layer is therefore right for one element size only.
(4) With the software renderer, and with `KIRIGAMI_LOWPOWER_HARDWARE` set, no shadow is drawn at all.

| # | element | property | the value the source gives | source | the crate today | verdict | visible effect |
|---|---|---|---|---|---|---|---|
| K9 | Qt Quick's menu | shadow | y 2, size 8, black 0.3: B20 confirmed; the curve above | qqc2-desktop-style Menu.qml `background` | unstated | UNSTATED | B20's numbers are right, but not the Qt Widgets menu's (K1): none if the preset follows Qt Widgets |
| K10 | Qt Quick's tooltip | shadow | y 4, size 16, black 0.2: B20 confirmed | ToolTip.qml `background` | unstated | UNSTATED | as K9, with K2 |
| K11 | `popover.panel` | shadow | y 4, size 8, black 0.3: B20 confirmed. As a CSS blur about 4 (T = 8.96 at 300 x 200) | Popup.qml `background` | unstated | UNSTATED | a narrow shadow, half as wide as "blur 8" would be |
| K12 | Kirigami's and qqc2's dialog, in the window | shadow | y 1, size 10 (twice the radius), black 0.3: B20 confirmed. As a CSS blur about 4.9 at 400 x 250 | kirigami Dialog.qml, qqc2-desktop-style Dialog.qml `background` | unstated | UNSTATED for a dialog in the window; a Qt Widgets dialog is a window (K6) | as K11 |
| K13 | `card.container` | first shadow | y 2, size 18, black 0.05: B20 confirmed. As a CSS blur about 10 at 300 x 150 | DefaultCardBackground.qml `shadow` | `CARD_SHADOW_ENABLED` true, no geometry | UNSTATED | a very faint halo |
| K14 | `card.container` | second shadow | a filled rectangle of the card's size and radius 5, **1 px lower** (a quarter of `smallSpacing` 4), behind the card; its colour is the card's own fill at alpha **0.6**, its value divided by 1.1: computed #e8e8e8 / #121416 at 0.6 for the fills #ffffff / #141618. Hidden while a card with `clickFeedback` is pressed | DefaultCardBackground.qml, the inner rectangle | none | UNSTATED | one visible row under the card, as under a button, but tinted from the fill and not black |
| K15 | overlay sheet | shadows | the card's two (its background is `DefaultCardBackground`) | controls/OverlaySheet.qml | no such widget | UNSTATED (no field) | none today |
| K16 | a drawer that lies over the window (modal) | shadow | not a blur but a gradient **5 px** wide (`cornerRadius`) beyond its inner edge: black 0.25 at the edge, 0.10 at 20 %, 0.02 at 35 %, 0 at 100 %, straight between them. A docked drawer has none | EdgeShadow.qml; controls/OverlayDrawer.qml | no such widget | UNSTATED (no field) | none today |
| K17 | passive notification (a toast) | shadow, opacity | y 2, size 9, black 0.4; the box at opacity 0.9 | PassiveNotificationsManager.qml | no such widget | UNSTATED (no field) | none today |

## 2. The segmented control: `SegmentedButton`, kirigami-addons 1.16.2

Read whole: `components/SegmentedButton.qml` (the look), `components/templates/SegmentedButton.qml` (the row), the
`DefaultContentItem` it fills itself with, and `AbstractButton` and `Label` under those. The file under `styles/Material` is for
that style only. The control sets no colour set of its own: it takes its surroundings' (Window on a page, Header in a tool
bar). The values below are the Window set's of Breeze Light / Dark.

| # | element | property | the value the source gives | source | the crate today | verdict | visible effect |
|---|---|---|---|---|---|---|---|
| K18 | `track` | fill, line, corners, padding | **none**: there is no track, only the segments side by side in a row | templates/SegmentedButton.qml | fill #eff0f1 / #202326, line #bcc0bf / #4d545b, corners 5 | WRONG | the box round the control goes |
| K19 | `segment` | spacing | **-1**: neighbours overlap by one pixel and share one line | templates/SegmentedButton.qml `spacing` | separator width 0, segments without a line | WRONG | one line between segments |
| K20 | `segment` | fill at rest | the set's BackgroundNormal, opaque: #eff0f1 / #202326 | SegmentedButton.qml `background.color` | none of its own; the track's, the same colour | RIGHT on the screen | none |
| K21 | `segment` | fill PRESSED and SELECTED | the set's **BackgroundAlternate: #e3e5e7 / #292c30** | `highlightBackground` (down or checked); BreezeLight.colors, BreezeDark.colors `[Colors:Window]` | SELECTED #3daee9; PRESSED #dee0e2 / #31363b | WRONG | **very visible**: the chosen segment is a pale grey in a blue line, not a blue block |
| K22 | `segment` | fill HOVER | the rest fill | the fill reads neither hover nor focus | #dee0e2 / #31363b | WRONG | hover changes the line only |
| K23 | `segment` | line at rest | 1 px, inside the box, Kirigami's interpolation of background and text at `frameContrast` 0.2: **#c2c5c9 / #474c51**, the crate's `popover_border` | `background.border`; colorutils.cpp `linearInterpolation` | none at rest; the track's | WRONG | each segment is outlined |
| K24 | `segment` | line HOVER, PRESSED, SELECTED, FOCUS_VISIBLE | 1 px in the set's DecorationFocus: **#3daee9** | `highlightBorder` | HOVER and PRESSED #bcc0bf / #4d545b; SELECTED none; focus none | WRONG | a blue line on all four sides |
| K25 | `segment` | order on the screen | a segment with the blue line lies **above** its neighbours (z 1 against 0), so that its line is whole. Two such segments side by side: the later one is on top | `z` | no field | UNSTATED (no field) | without it one side of the blue line is covered |
| K26 | `segment` | corners | **6** (`mediumSpacing`) on the outer corners of the first and the last segment, 0 elsewhere; mirrored from right to left | `background.corners` | track 5 | WRONG | a little rounder than a button |
| K27 | `segment` | padding | 6 on all sides, from the outer edge (the line included), so **5** from the line's inner edge | `padding` (`mediumSpacing`); the bordered background fills the button | unstated | UNSTATED | |
| K28 | `segment` | size | height: the content + 12; as tall as the row gives (it fills the row). With an icon 22 + 12 = **34**; with text alone the label's line + 12, 30 for a line of 18. Width: the content + 12, **at least the height**. No fixed least height | `Layout.fillHeight`, `Layout.minimumWidth`; AbstractButton.qml (qtdeclarative) | least height 30 | WRONG with an icon; equal for text at the default font | segments with icons grow to 34 |
| K29 | `segment` | icon | 22 x 22 (`smallMedium`), before the text, 6 px from it (`mediumSpacing`); `IconOnly` where the action asks for it | `icon`; DefaultContentItem.qml | unstated | UNSTATED | |
| K30 | `label` | font, colour, alignment | the general font at normal weight; the set's ForegroundNormal **in every enabled state, selected too**; centred, cut off with an ellipsis | DefaultContentItem.qml `labelItem`; Label.qml | SELECTED #ffffff / #fcfcfc | WRONG | dark text on the chosen segment in the light scheme |
| K31 | `segment` | shadow | a filled rectangle of the segment's size and corners, **1 px lower**, black at **0.1**, no blur; also under a selected segment; none while pressed or disabled | the inner `ShadowedRectangle` | track: none | WRONG | a faint line below, weaker than a button's (0.125) |
| K32 | `segment`, `label` | DISABLED | no rule of its own but the missing shadow; every colour from the Disabled group, the text from **ForegroundInactive** of that group. Computed: fill #e3e5e7 / #1f2124, selected #d8dadd / #272a2e, line #d6d7d9 / #2c2f33, selected line #9cd1eb / #285065, text #b8bfc5 / #4a4e53. Full opacity | DefaultContentItem.qml `color`; plasmadesktoptheme.cpp `syncColors`. The colours: the `kde_effects` vectors on the branch `v0.8.0-rc1`, the line by `linearInterpolation`'s formula on their 8-bit values | no rule; opacity 1.0 | UNSTATED | a disabled control fades. The dark line may be one step off (16-bit inputs in Qt) |
| K33 | `segment` | FOCUS_VISIBLE | the blue line only; no ring outside | `highlightBorder` | the focus ring of the preset | WRONG | no 2 px ring round a segment |
| K34 | `segment` | transition | fill and line each 100 ms (`shortDuration`), ease-out cubic. Each is switched on only while the segment is (or turns) highlighted, so the way back is meant to be immediate | the two `Behavior`s | unstated | UNSTATED | the order in which QML updates the switch and the colour was not tested |
| K35 | the control | keyboard | the first segment takes the focus first | `focus` | no field | UNSTATED (no field) | none |

## 3. Marks and arrows

The check box and the radio button are drawn in a cell of 20; their box or circle is 16, 2 px inside it (U35). Positions here are in
that 16 px box, from its top left corner.

| # | element | property | the value the source gives | source | the crate today | verdict | visible effect |
|---|---|---|---|---|---|---|---|
| K36 | `checkbox.checkmark` | shape, CHECKED | one open line through **(4, 8), (7, 11), (12.5, 5.5)**; pen **2** (2 x 1.001), square ends, mitred corner, not filled. Length 12.0 | breezehelper.cpp `renderCheckBox`; qpen.cpp (default cap: square) | the width 2 (RIGHT), no shape | UNSTATED (shape) | the toolkit's own mark is drawn today |
| K37 | `checkbox.checkmark` | shape, INDETERMINATE | **three filled squares of 2 x 2**, not a bar: left edges at x 3, 7, 11, all from y 7 to 9 (4 px from one to the next, centred) | `renderCheckBox`, `CheckPartial` | the colour only | UNSTATED (shape) | three dots instead of a dash |
| K38 | both marks | colour | the Text role ([Colors:View] ForegroundNormal), from the Disabled group when disabled | `renderCheckBox` | the same | RIGHT | none |
| K39 | `radio.dot` | size, colour | a filled circle of **6**, centred, Text role, no line | `renderRadioButton` | 6, the same | RIGHT | none |
| K40 | check mark in a menu | look | **the whole check box**, 16 px, with its line and fill, not a bare mark: an unchecked item shows an empty box. An item of an exclusive group shows the radio button the same way. A hovered item's box gets the hover line | breezestyle.cpp `drawMenuItemControl` | no part for it in `MenuWidget` | UNSTATED (no field) | gpui, egui and iced draw a mark of their own |
| K41 | the same | place | the 20 px cell starts 4 from the item's left edge, so the box at 6, centred on the line. In a menu with any checkable item the column is kept for all items: the icon column starts at 31 instead of 12, text without icons at 35 instead of 16 | `drawMenuItemControl`; breezemetrics.h `MenuItem_*`, `CheckBox_Size` | `MENU_ITEM_PADDING_LEFT` 14, right for a menu without checkable items | UNSTATED (no field) | icons and texts stand 19 px further right in such a menu |
| K42 | every arrow of Breeze | shape | an open angle with sides at 45 degrees in a square of 10 (or the space, if smaller): down **(0.5, 3.5), (5, 8), (9.5, 3.5)**; up (0.5, 6.5), (5, 2), (9.5, 6.5); right (3.5, 0.5), (8, 5), (3.5, 9.5); left mirrored. Pen **1** (1.001), square ends, mitred corner. So 9 wide and 4.5 high between the pen's middle lines | breezehelper.cpp `renderArrow`; `ArrowSize` 10 | size 10 for the combo box and the expander, no shape | UNSTATED (shape); the size RIGHT | thinner and flatter than most toolkits' chevrons |
| K43 | `menu.submenu_arrow` | size, place, colour | the right arrow, 10, centred in a column of 20 whose right edge is 4 from the item's; WindowText mixed 15 % towards Window: **#424447 / #dbdbdc**; on a pressed item HighlightedText unmixed; hovered as at rest; Disabled group when disabled | `drawMenuItemControl`; breezehelper.cpp `arrowColor`, `arrowShade` | unstated | UNSTATED | colours computed by the mix |
| K44 | `combo_box.chevron` | colour | ButtonText mixed 15 % towards Button: **#444649 / #dcdddd**; with the focus and no pointer on it WindowText unmixed (#232629 / #fcfcfc); disabled or without items the Disabled group's mix, about #b3b4b5 / #636568 | breezestyle.cpp `drawComboBoxComplexControl` | size 10, no colour | UNSTATED | a softer arrow. Computed from 8-bit colours; the disabled ones may be one step off |
| K45 | `combo_box.chevron` | place | centred in the 20 px column, whose right edge is 2 from the widget's edge: the inner edge of the visible line | `subControlRect` (combo box), `Frame_FrameWidth` 2 | column 20, right padding 0 | RIGHT | none |
| K46 | tree and spin box arrows | size, colour | the same shape, 10; Text mixed 15 % towards Base: #444749 / #d9dada; under the pointer DecorationHover | `drawIndicatorBranchPrimitive`, `renderSpinBoxArrow` | no such part | UNSTATED (no field) | none today |
| K47 | `list.header` sort arrow | direction, colour | the same shape in the header's button mix (as K44 at rest); **points up for an ascending sort**, down for a descending one: Qt asks for the down arrow when ascending, and `ViewInvertSortIndicator` (default true) swaps it | `drawIndicatorHeaderArrowPrimitive`; breeze.kcfg; qheaderview.cpp (the option's `sortIndicator`) | no field | UNSTATED (no field) | |
| K48 | Qt Quick's menu | submenu arrow | an icon, `go-next-symbolic`, 16 | MenuItem.qml `arrow` | as K43 | UNSTATED | none: Qt Widgets' comes first (K43) |

## 4. Animation

**The speed setting**: kdeglobals `[KDE] AnimationDurationFactor`, 1 by default (kwin.kcfg). Four readers:

- Breeze (breezestyle.cpp `loadGlobalAnimationSettings`): the duration becomes the factor x 100 ms; 0 (or less than one ms)
  switches its animations off. Where the key is not set, breezerc's `AnimationsDuration` (100) counts.
- Kirigami on Plasma (plasmadesktopunits.cpp `updateAnimationSpeed`): `longDuration` = 200 x factor (the 200 may be changed
  in plasmarc `[Units]`), at least 1; `veryShort`, `short` and `veryLong` are a quarter, a half and twice of it.
- KWin (effect.cpp `animationTime`): each effect's time x factor, at least 1 ms.
- Qt 6.12 (khintssettings.cpp `determineMotionPreference`): reduced motion exactly where the factor is 0. The crate's reader
  does the same: RIGHT.

| # | element | property | the value the source gives | source | the crate today | verdict | visible effect |
|---|---|---|---|---|---|---|---|
| K49 | Qt Widgets controls | duration, curve | **100 ms, linear**, shown in **10 steps**; backwards the same. A change of direction runs back from where it is | breeze.kcfg `AnimationsDuration`, `AnimationSteps`; breezeanimations.cpp `setupEngines`; breezeanimationdata.h `digitize`; breezewidgetstatedata.cpp `updateState`; qvariantanimation.cpp (default curve linear) | `motion_tokens` all unstated | UNSTATED | controls fade as in Breeze instead of at the toolkit's speed |
| K50 | what those 100 ms cover | hover, press, focus | hover and focus line of buttons, fields, combo boxes, sliders, tabs, headers, scroll bar handles; the pressed fill of a button; the arrows of combo and spin boxes; enabled to disabled | breezeanimations.cpp `registerWidget`; breezestyle.cpp, the `updateState` calls | as K49 | UNSTATED | |
| K51 | menus, menu bar titles, list rows, the focus ring (2 px frame), the caret | highlight | **no animation**: at once | `drawMenuItemControl`, `drawMenuBarItemControl`, `drawPanelItemViewItemPrimitive`, `drawFocusFrame` use no engine | as K49 | UNSTATED | a toolkit's fade on menu rows would be wrong |
| K52 | check box | the mark | drawn along its line from its left end within 100 ms, linear; the fill fades in at the same time and the line turns blue at the end. The three dots are meant to come one by one at 1/3, 2/3 and 3/3, but the brush is still transparent then: read literally they appear at the end. Unchecking: the fill fades, the mark goes at once | breezehelper.cpp `renderCheckBox`, `renderCheckBoxBackground` (`CheckAnimated`); breezestyle.cpp `drawIndicatorCheckBoxPrimitive` | as K49 | UNSTATED | after a change of the speed while the application runs, older widgets take half the time (breezewidgetstateengine.h `setDuration`) |
| K53 | radio button | the dot | grows from 0 to 6 in 100 ms, linear, and shrinks the same way; the fill fades in | `renderRadioButton`, `renderRadioButtonBackground` | as K49 | UNSTATED | |
| K54 | `switch` | handle | slides in at most **100 ms**, speeding up and slowing down; as it also moves at no less than 200 px a second and has 18 px to go, in about 90 ms (computed); not while it is dragged. The handle's colour 100 ms, ease-in cubic. The on colour grows with the handle. Line and track colours at once | SwitchIndicator.qml; qquicksmoothedanimation.cpp (velocity 200, the shorter of the two counts) | unstated | UNSTATED | |
| K55 | `progress_bar`, a known value | motion | **none**: the bar jumps to the new value | breezestyle.cpp `progressBarContentsRect`, `drawProgressBarContentsControl`: no engine for the value | unstated | UNSTATED | a toolkit that glides the bar differs from KDE |
| K56 | `progress_bar`, unknown | look, period | stripes over the whole bar: 14 px in the accent, 14 px in the accent mixed 70 % towards the window (computed #badcef / #294d61), moving 28 px in **800 ms**, linear, endless, in reading direction. The speed setting does not change it; only `ProgressBarAnimated` stops it | breeze.kcfg `ProgressBarBusyStepDuration`; breezebusyindicatorengine.cpp; breezehelper.cpp `renderProgressBarBusyContents`; `ProgressBar_BusyIndicatorSize` 14 | period `None` | UNSTATED | moving stripes instead of the toolkit's sliding block; the model has a period but no pattern |
| K57 | `tab` | change of tab | the new tab and its page at once; only an unselected tab's hover fill fades (100 ms, linear). Page transitions exist but are off by default | breeze.kcfg `StackedWidgetTransitionsEnabled` false; breezestyle.cpp `drawTabBarTabShapeControl`; qqc2 TabBar.qml `highlightMoveDuration` 0 | unstated | UNSTATED | no sliding indicator |
| K58 | Kirigami's units | durations | veryShort 50, short 100, long 200, veryLong 400 ms; `humanMoment` 2000; no curve belongs to them, each use names its own | units.cpp | as K49 | UNSTATED | which of them become `fast`, `standard`, `emphasized` is a decision, not a fact |
| K59 | menu, tooltip, combo box list as windows (Qt Widgets) | appear, vanish | by KWin: opacity 0 to 1 in **150 ms, linear**; out in **600 ms, ease-out quart**. Qt's own fade is off (`GraphicEffectsLevel` 0) | kwin fadingpopups/main.js, on by default; khintssettings.cpp `UiEffects` | no field | UNSTATED (no field) | a popup drawn inside the window gets no such help; KWin gives it to one with a window of its own |
| K60 | Qt Quick's menu, popover, tooltip | appear, vanish | menu 100 ms, ease-in-out quad; popover 200 ms, ease-in-out quad; tooltip 200 ms, ease-out cubic; opacity only, the same both ways | Menu.qml, Popup.qml, ToolTip.qml `enter`, `exit` | no field | UNSTATED (no field) | |
| K61 | a dialog that is a window (every Qt Widgets dialog) | entrance | by KWin: from **scale 0.8 and opacity 0 to full in 200 ms, ease-out cubic**; closing the reverse, ease-in cubic | kwin scale/main.js and main.xml, on by default | `FadeRise` | WRONG if the preset's dialog is the Qt Widgets one; see K62 | KWin does it to the application's window by itself |
| K62 | a dialog in the window (Kirigami.Dialog) | entrance | opacity 0 to 1 and **36 px** upwards to its place (2 x `gridUnit`), **200 ms, ease-in-out quad**; closing the reverse. qqc2's own `Dialog` only fades. An overlay sheet rises 90 px | kirigami Dialog.qml, OverlaySheet.qml; qqc2-desktop-style Dialog.qml | `FadeRise` (RIGHT), no distance or time | RIGHT; duration, curve and distance UNSTATED | |
| K63 | behind a modal dialog | `colors.scrim` | in the window: **black 0.3** over it (Kirigami's and qqc2's dialog), 0.5 under an overlay sheet, fading in 200 ms. Behind a dialog window KWin takes the parent window to 40 % saturation and 60 % brightness in 300 ms | Dialog.qml `QQC2.Overlay.modal`, OverlaySheet.qml; kwin dialogparent/main.js, on by default | `None` | UNSTATED | the toolkit's own scrim today |
| K64 | window | shadow on activation | the shadow's change between active and inactive: 100 ms x factor, cubic. Colours and title change at once | breezedecoration.cpp `reconfigure`, `updateAnimationState` | no field | UNSTATED (no field) | none |

## 5. Dialogs, spinner, search match, caret, views, scrolling

| # | element | property | the value the source gives | source | the crate today | verdict | visible effect |
|---|---|---|---|---|---|---|---|
| K65 | `dialog` | place | a dialog window: centred on its parent window's frame, moved only to stay inside the work area; without a parent (or with several on the desktop) centred on the screen. In the window: centred both ways; an overlay sheet never higher than 54 px below the top | kwin placement.cpp `placeDialog`, `placeOnMainWindow`, kwin.kcfg `Placement` (Centered); Dialog.qml; OverlaySheet.qml `y` | no field | UNSTATED (no field) | a toolkit that hangs a dialog near the top differs |
| K66 | `dialog` | button order and alignment | from the left: Help, Reset, then the free space, then Yes, No, Action, Accept (OK), further accepting buttons, Apply, Destructive, Reject (Cancel). So the buttons stand at the **right end**, OK left of Cancel, and Help and Reset at the left end. Never centred (`SH_MessageBox_CenterButtons` false). qqc2's box: right, gap 6, padding 8 | qplatformdialoghelper.cpp `KdeLayout`; qdialogbuttonbox.cpp `layoutButtons`; breezestyle.cpp `styleHint`; DialogButtonBox.qml | `PrimaryLeft`, gap 6 | RIGHT (confirms U77, U76); the alignment and the left group have no field | none |
| K67 | `dialog` | button icons | yes: OK `dialog-ok`, Cancel `dialog-cancel` and so on, unless `ShowIconsOnPushButtons` is false | kstyle.cpp `standardIcon`; breezestyle.cpp `styleHint`; DialogButtonBox.qml | no field | UNSTATED (no field) | KDE's OK and Cancel carry icons |
| K68 | `spinner` | icon, turn time | `process-working-symbolic`, one turn in 2000 ms, linear, clockwise, not changed by the speed setting (B9, B10, D21 confirmed). With animations off (factor 0) it stands still. It fades in and out in 100 ms, ease-out cubic | BusyIndicator.qml | period `None`, colour the accent | UNSTATED (period), WRONG (colour, B9) | |
| K69 | `spinner` | drawn size | the control is 36, but **the icon in it is drawn at 32**, centred: `Kirigami.Icon` rounds down to the next icon size. The cog itself fills 16 of the picture's 22 units, so about 23 px (computed) | BusyIndicator.qml; icon.cpp `updatePaintedGeometry`, `roundToIconSize` (default true); units.cpp `roundedIconSize`; process-working-symbolic.svg | diameter 36 | **WRONG as the visible size**; right as the control's | today's ring of 36 is half as large again as KDE's cog. Contradicts U58 |
| K70 | `spinner` in Qt Widgets | icon, size | KBusyIndicatorWidget turns `view-refresh` (two arrows), not the cog: 2000 ms, linear; least size the small icon, 16 | kbusyindicatorwidget.cpp | as K68 | UNSTATED | kde.md B10 calls it "the same", which holds for the time only. By the rule "Qt Widgets first" this icon would count: a question for the rationale |
| K71 | search match | `colors.find_highlight` | KTextEditor: **#ffff00 / #414857** behind the text, the text in its normal colour; a replaced match #00ff00 / #808021. The theme follows the palette by default | breeze-light.theme, breeze-dark.theme `SearchHighlight`, `ReplaceHighlight`; katesearchbar.cpp `updateHighlightColors`; kateconfig.cpp (`Auto Color Theme Selection`) | `None` | UNSTATED | yellow, or a blue grey in dark. No colour of the scheme is behind it: under another scheme it stays |
| K72 | search match in settings pages | look | a 2 px line in the highlight colour round the found element, radius 5, no fill | kirigami-addons ConfigurationSearch.qml | no field | UNSTATED (no field) | none |
| K73 | `caret` | width, shape | **1 px**, an upright bar, as high as the line. KDE sets no width, so Qt's 1 counts; Qt Quick's is 1 as well. (KTextEditor draws its own with 2) | qplatformtheme.cpp `TextCursorWidth`; qcommonstyle.cpp `PM_TextCursorWidth`; qquicktextinput.cpp `cursorRectangle`; katerenderer.cpp `paintCaret` | `width` and `shape` `None` | UNSTATED | toolkits with a wider caret become KDE's |
| K74 | `caret` | blink | on 500, off 500, from `CursorBlinkRate` 1000, bounded to 200 to 2000, 0 for none; endless; goes on while text is selected | khintssettings.cpp; qwidgetlinecontrol.cpp `updateCursorBlinking`; qcommonstyle.cpp `SH_BlinkCursorWhenTextSelected` | 500 / 500, no timeout | RIGHT | none |
| K75 | `list` as a table | grid | **shown by default**, 1 px solid, in the Mid role: #c4c8cc / #1c1f21 (measured in `docs/evidence/breeze-offscreen/2026-12-01`, `table_light.txt`, `table_dark.txt`); Breeze changes neither. Lists and trees have none | qtableview_p.h (`showGrid`), qcommonstyle.cpp `SH_Table_GridLineColor` | `grid_color` the same | RIGHT | none |
| K76 | `list` | alternate rows | **off by default** in Qt Widgets and in Kirigami; an application turns them on | qabstractitemview.cpp (`alternatingColors`); platformtheme.cpp `useAlternateBackgroundColor`; DefaultListItemBackground.qml | the fill of an alternate row (#f7f7f7 / #1d1f22); nothing says whether they are on | RIGHT (the colour); the default has no field | a connector or a showcase that stripes by default is not KDE's default |
| K77 | scroll wheel, Qt Widgets | distance, motion | 3 lines a notch (`WheelScrollLines`) x 20 px = **60 px** in a scroll area; lists and tables 3 rows (they scroll by rows); at most one page, one page with Ctrl or Shift. **At once**, no gliding | khintssettings.cpp; qabstractslider.cpp `scrollByDelta`; qplatformtheme.cpp `ScrollSingleStepDistance`; qcommonstyle.cpp `SH_ItemView_ScrollMode` | no field | UNSTATED (no field) | |
| K78 | scroll wheel, Kirigami | distance, motion | 60 px a notch, gliding **200 ms, ease-out cubic** (shorter for less than a notch, at least 50 ms, nothing for 2 px or less); off with kdeglobals `[KDE] SmoothScroll` false (default true) | wheelhandler.cpp, .h; settings.cpp | no field | UNSTATED (no field) | |
| K79 | kinetic scrolling | touch pad | Qt Widgets: none by itself (Breeze and Qt's views start no `QScroller`). Kirigami: after the fingers lift, 2.5 x the speed of the last events, slowed by 10,000 px/s^2 (4000 x 2.5), ease-out quad, stopping at the end | wheelhandler.cpp `startInertiaScrolling`; qabstractitemview.cpp (only reacts to a `QScroller` an application made) | no field | UNSTATED (no field) | |
| K80 | overscroll | at the end | none with wheel or touch pad, in both: the position is bounded. By touch Qt Quick's default holds: the content can be dragged past the end and springs back, at most 150 px after a flick, flick slowed by 1500 px/s^2, at most 2500 px/s. Sheets, tab bars and button boxes stop at the end | wheelhandler.cpp; qquickflickable.cpp (`DragAndOvershootBounds`), qquickflickablebehavior_p.h; qplatformtheme.cpp `Flick*` | no field | UNSTATED (no field) | |
| K81 | scroll bar, Qt Quick | hover | the hovered look fades in over the resting one in 200 ms, ease-in-out quad | ScrollBar.qml `transitions` | unstated | UNSTATED | none: Qt Widgets' takes 100 ms (K49) |
| K82 | `timings` | tooltip | shown after 700 (RIGHT); hidden after 10,000 ms + 40 for each character over 100, and 300 ms after it is told to go; within 2000 ms after one tooltip the next comes after 20 ms. Qt Quick's never goes by itself | qtooltip.cpp `restartExpireTimer`, `hideTip`; qcommonstyle.cpp `SH_ToolTip_FallAsleepDelay`; qapplication.cpp; ToolTip.qml | `tooltip_hide_ms`, `tooltip_reshow_ms` `None` | UNSTATED | |
| K83 | `timings` | submenu, double click, drag | submenu opens after **150 ms**; double click 400 ms; a drag starts after 10 px | breezestyle.cpp `SH_Menu_SubMenuPopupDelay`; khintssettings.cpp | `menu_hover_open_ms`, `double_click_ms`, `drag_threshold_px` `None` (the last two come from the reader where the desktop states them) | UNSTATED | |

## 6. kde.md's open rows

Every row whose verdict is open, names two values, or says that something was not read or measured.

| # | row of kde.md | what was open | result |
|---|---|---|---|
| O1 | B20, and "Shadow geometry" in §7 | what Kirigami's `size` means; Breeze's helper named, not quoted | **settled**: §1. The menu's and the tooltip's numbers in B20 are Qt Quick's |
| O2 | D8, U22, U84 | tab bar or `SegmentedButton` | **settled** by the rationale's C12; the whole control is §2. U84's "keep 30" falls with it (K28) |
| O3 | D10, D11 | Kirigami's `LinkButton` or Qt's rich text | decided in the rationale (C2, rule 3); both readings hold at 6.33.0, LinkButton.qml is unchanged |
| O4 | D21, D22, U59, U60 | spinner's stroke and least size: no source | **still NO SOURCE**: the cog has no stroke, and neither BusyIndicator nor the Icon states a floor. KBusyIndicatorWidget has a least size, 16, for its own icon (K70) |
| O5 | D28, U24 | dark icon theme: the global theme's or the key's default | decided (`breeze-dark`); khintssettings.cpp at 6.8.4 still has `breeze` as the key's default |
| O6 | U18 | selected tab: #eff0f1 or #f4f5f5 | reading cannot choose: both are Breeze's, for two kinds of tab bar. `breezehelper.cpp` is unchanged |
| O7 | U33 | section gap: no source | **still NO SOURCE** as a constant. The one distance between sections stays FormLayout.qml's `largeSpacing` x 2 = 16, confirmed at 6.33.0 |
| O8 | U43 | tooltip's greatest width: 264 or none | decided (264); ToolTip.qml at 6.33.0 still has 14 x `gridUnit`, and its comment calls the number "basically arbitrary" |
| O9 | U79 | combo box's least width: no source | **still NO SOURCE** for Qt Widgets; Qt Quick's 75 px for the text confirmed (ComboBox.qml) |
| O10 | U46 | the document margin 4 not read again | **settled**: 4 (qtextdocument_p.cpp, `documentMargin`), and the frame is 2 (breezestyle.cpp `PM_DefaultFrameWidth`, breezemetrics.h): 5 is right. A text view alone in a window's layout gets no frame |
| O11 | R10 | the rule for an unnamed scheme not read again upstream | **settled**: khintssettings.cpp `determineColorScheme`: dark where `qGray` of the window colour is below 192, else light. The reader's rule is right |
| O12 | B19 | gpui's and iced's status bar not read | **settled**: both draw the top edge only. gpui-component 0.13.0 `StatusBar` draws a 1 px top border in `status_bar_border`; iced has no such widget, the showcase lays a horizontal rule above its bar |
| O13 | §7, the sidebar's own line | which edge, what colour | **settled by reading**, see S1 and S2 below |
| O14 | §7, the title bar; D33 to D35, B16 | read, never seen on a KWin desktop | the files are unchanged at 6.8.4, the reading stands; **a capture is still missing** |
| O15 | §7, disabled colours one step off; §7, derived values not generated again | arithmetic, not a source | not a question of reading; K32 and K44 carry the same caution |
| O16 | §7, qqc2's check box, combo box, progress bar and slider | only Qt Widgets measured | **the reading agrees**: CheckIndicator.qml and ProgressBar.qml hand the drawing to `StyleItem` with the Qt Widgets element; not measured |
| O17 | D37 | line box 17.68 measured, the rule inferred | not settled here: it is font measuring, no KDE source states it |

| # | element | property | the value the source gives | source | the crate today | verdict | visible effect |
|---|---|---|---|---|---|---|---|
| S1 | `sidebar.container`, Kirigami's docked drawer | line | **one edge**, the one towards the content, 1 px, drawn just outside the drawer; Kirigami's interpolation in the **Header** set: computed #b5b9bd / #4e5359. It is the `Separator` of controls/OverlayDrawer.qml; kde.md looked in the file of that name under `templates`. Beside a tool bar the top part of the line is 8 px shorter at both ends | controls/OverlayDrawer.qml; Separator.qml; colorutils.cpp | four sides, #bcc0bf / #4d545b | WRONG | the box round the side bar becomes one line |
| S2 | `sidebar.container`, Qt Widgets' page list (KPageView) | line | **one edge**, the right one (left from right to left), 1 px, in the **Inactive Highlight #c2e0f5 / #1b4155**, with the focus in Highlight #3daee9 | breezestyle.cpp `polishScrollArea`, `drawFramePrimitive`; breezehelper.cpp `sidePanelOutlineColor`, `renderSidePanelFrame`; breeze.kcfg `SidePanelDrawFrame` false | as S1 | WRONG | a pale blue line. Two sources: Qt Widgets' comes first by the rationale's C2 |

## 7. Not found

- **An own shadow of Breeze for anything but the windows and controls above.** Searched `breeze/kstyle` for "shadow": the
  rest is the inner line of scroll areas (breezeframeshadow.cpp) and the old MDI windows. No shadow for cards, list frames, tabs or the
  switch; SwitchIndicator.qml has none either.
- **Durations for the focus ring, menu rows and list rows**: looked for an engine call in the functions that draw them; there
  is none (K51).
- **A curve that belongs to Kirigami's durations**: units.h and units.cpp hold numbers only.
- **A search highlight in the colour scheme**: BreezeLight.colors, BreezeDark.colors and KColorScheme have no such role; the
  only one is the editor theme's (K71). Kirigami's own files have none.
- **The wheel of Qt Widgets with `SmoothScroll`**: searched breeze, plasma-integration and frameworkintegration; only
  Kirigami reads the key.
- **Which icon file KIconLoader picks for the 32 px spinner**: the theme has `process-working-symbolic` in 16 and 22 only
  (32 and 24 answered 404 in breeze-icons); the choice is made in KIconThemes, which was not read. The two files were not compared.
- **The key repeat**: KWin takes rate and delay from its input settings; their defaults were not looked up.
- **The caret's look inside Qt Quick's tablet mode** (`MobileCursor`) was left out: not a desktop's.
