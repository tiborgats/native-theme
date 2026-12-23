# KDE (kde-breeze): what the platform's own source says, for 0.8.3

Read and measured 2026-12-13. Builder: `native-theme/src/presets/kde.rs` at `41ce9e823`. Pins, as the builder names
them: breeze v6.8.2 (`kstyle/` byte-identical at f0b1d753 and at v6.8.4; the colour schemes differ only in translated
names), kcolorscheme, kguiaddons, kirigami, qqc2-desktop-style, kwidgetsaddons, frameworkintegration, kio and
breeze-icons v6.31.0, plasma-integration, plasma-workspace and kwin v6.8.2, qtbase v6.11.0 (v6.12.0 where named),
qtdeclarative v6.11.0, kirigami-addons v1.10.0 (not a pin of the builder). Every file was fetched from GitHub's raw
mirrors and opened; every code quote below was searched for in the fetched file by a script, and found.

**Measured for this file** (M1, M2, the last section): the installed Breeze 6.8.4 under Qt 6.12.1, offscreen, with the
recipe and the `kdeglobals` of `docs/evidence/breeze-offscreen/` (the same sha256 sums). The readings back a source line
in each row; none stands alone except where a row says so. They are not in `docs/evidence/` yet.

Units: the model's (`docs/archive/v0.8.0-spec.md` §2): a part's box is its visible outline, `corners` round that outline,
the stroke lies inside it, `padding` starts at the stroke's inner edge; a pen of 1.001 px is stated 1.001 where Breeze
strokes a part with it (core rounds 38 and 39, probe FP: `kde-measure/batch/frame-pen-rows.md`), 1 where the probe
recorded 1.0; the pen's centre line lies `stroke_inset` inside the outline where probe FP recorded it off half the
pen (0.5015, 0.5005, 0.5; core round 39, `reviews/design-pen-inset.md`), half the pen elsewhere. `A / B` is light / dark. Breeze
draws several controls smaller than their widget (1 px in for buttons, combo boxes and slider handles, 2 px in for check
boxes and radio buttons): the builder already takes that off the push button (82), not off the others.

## 1. Disputed values (the backlog's and r4/kde.md's)

| # | home | builder constant/function | value today | value the source gives | source | verdict | replaced by the system reader on a live desktop? | visible effect |
|---|---|---|---|---|---|---|---|---|
| D1 | `colors.window.border` L / D (0.7.2 `defaults.border.color`), and through it the line of input, text area, list, status bar, sidebar, separator, expander, segmented control | `window_border` | #bcc0bf / #4d545b | **#c6c8c9 / #4c4e51** = `mix(Window, WindowText, frameContrast 0.2)` | breezehelper.cpp:144 `QColor outline(KColorUtils::mix(palette.color(QPalette::Window), palette.color(QPalette::WindowText), frameIntensityBias()))`, :331 `separatorColor` the same mix (breeze v6.8.2); 0.2: kcolorscheme.cpp:532 (v6.31.0). Measured M1: line edit, list, text edit, `QFrame::HLine`, status bar line all #c6c8c9 / #4c4e51 | `WRONG` | no: the reader states no border and `derive()` does not derive it (only a palette replaces it). It has to be derived like `checkbox_frame`, the same mix | every field, list, separator and status bar line: lighter in light, a little darker and neutral in dark; the two-tone look (this grey beside the sourced #c6c8c9 of check boxes, tabs, menus) goes |
| D2 | `slider.active_track` fill, DISABLED | `window_border` (shared) | #bcc0bf / #4d545b | **no value fill**: the whole groove in the groove's own disabled colour, #d9dcdd / #2a2b2e | breezestyle.cpp:8071-8072 `if (!enabled) { _helper->renderSliderGroove(painter, grooveRect, grooveColor, …)`: one groove, no second call (breeze v6.8.2). Measured M1: columns left and right of the disabled handle alike, #d9dcdd / #2a2b2e | `WRONG` | no: `lay_system_over` and `derive()` leave it, so Breeze's value stays under every colour scheme | a disabled slider no longer shows a grey value part |
| D3 | `slider.track` fill, DISABLED | `slider_disabled` (shared) | #dee0e2 / #2d3035 | **#d9dcdd / #2a2b2e** = Disabled WindowText at 0.2 x 0.7 over Disabled Window | breezestyle.cpp:8069 `alphaColor(palette.color(QPalette::WindowText), 0.2)`; breezehelper.cpp:1094 `overlayColors(bg, alphaColor(fg, 0.7))` (breeze v6.8.2); Disabled palette kcolorscheme.cpp:381-391, rc1 `kde_effects.tsv`. Measured M1 exactly | `WRONG` | no: `lay_system_over` and `derive()` leave it, so Breeze's value stays under every colour scheme | disabled groove slightly darker |
| D4 | `slider.thumb` fill, DISABLED | `slider_disabled` (shared) | #dee0e2 / #2d3035 | **#f0f0f0 / #272a2e** = Disabled Button (`button_disabled_background`) | breezestyle.cpp:8122 `const auto &background = palette.color(QPalette::Button);` (breeze v6.8.2). Measured M1 #f0f0f0 / #272a2e | `WRONG` | no: `lay_system_over` and `derive()` leave it, so Breeze's value stays under every colour scheme | the disabled handle stands out from its groove again (today both have one colour, so the handle's fill vanishes in the groove) |
| D5 | `splitter.handle` HOVER, PRESSED | `checkbox_frame` (the constant `window_border` still carries the old key `splitter.hover_color` in its comment) | #c6c8c9 / #4c4e51 | the same, separatorColor() in every state | breezestyle.cpp:7584 `painter->setBrush(_helper->separatorColor(option->palette));` (breeze v6.8.2) | `FIXED ALREADY` | yes, derived | none; the stale `splitter.hover_color … (uncited)` comment goes |
| D6 | `switch.track` off, on, HOVER, DISABLED | `switch_off`, `switch_on`, `switch_disabled_off`, `switch_disabled_on` | #e6e7e7, #92cae8, #e9e9e9, #e6e7e8 / #3e4144, #3e7797, #2e3135, #26292c | the same; hover reads no fill | SwitchIndicator.qml:49, :62, :77 (qqc2-desktop-style v6.31.0): no `color` binding reads `hovered`; values `qt_tint.tsv` | `FIXED ALREADY` | off and on yes; disabled no | none |
| D7 | on-selection text, light: `menu.hover_text_color`, `segmented_control.active_text_color`, `button.active_text_color` | `window_foreground`, `selection_foreground`, `button_foreground` | #232629, #ffffff, #232629 | the same | BreezeLight.colors:95 `ForegroundNormal=255,255,255`; breezestyle.cpp:5358-5362 (ButtonText) (breeze v6.8.2) | `FIXED ALREADY` | yes | none (the backlog's #fcfcfc is gone) |
| D8 | `segmented_control.segment` fill, HOVER L / D | `segment_hover` | #dee0e2 / #31363b | as the tab bar proxy **#3daee933** (shows #cbe3f0 / #263f4d over the window); as KDE's own `SegmentedButton`: no hover fill, a `focusColor` border | proxy: breezehelper.cpp:1497 `alphaColor(hoverColor(palette), 0.2)` (breeze v6.8.2); own control: kirigami-addons v1.10.0 SegmentedButton.qml:92-100 (the fill reads `down \|\| checked` only), :104-105 (`highlightBorder` with `hovered` gives `focusColor`) | `CHOICE` | no: `lay_system_over` and `derive()` leave it, so Breeze's value stays under every colour scheme (with #3daee933 it should follow `decoration_hover`, as `tab_hover` does) | **better for 0.8.3: #3daee933**: the widget's other cells take the tab bar, so one source; today's greys have no source at all. `SegmentedButton` is KDE's real segmented control, but it changes the whole widget (checked fill, outline, radius 6, gap 2): a change of its own |
| D9 | `expander.arrow` colour L / D | `expander_arrow` | #232629 / #fcfcfc | **#424447 / #dbdbdc** = `mix(WindowText, Window, 0.15)`; under the pointer `hoverColor` #3daee9 | breezestyle.cpp:4466 `color = _helper->arrowColor(palette, QPalette::WindowText);`, :4420-4421 (hover); breezehelper.cpp:38 `arrowShade = 0.15`, :212 (breeze v6.8.2); the primitive is the group box's: kcollapsiblegroupbox.cpp:175 (kwidgetsaddons v6.31.0); arithmetic `compute.py` | `WRONG` | no: `lay_system_over` and `derive()` leave it, so Breeze's value stays under every colour scheme | a softer arrow; with the HOVER rule it turns blue under the pointer |
| D10 | `link.label` colour, DISABLED L / D | `link_disabled` | #a3cae2 / #164160 | (a) Kirigami `LinkButton`: **#a0a1a3 / #686a6c**, not underlined; (b) a Qt Widgets rich-text link: unchanged, #2980b9 / #1d99f3 (measured M1) | (a) templates/LinkButton.qml:73 `property color disabledColor: Platform.Theme.textColor`, :87-88 (kirigami v6.31.0), from the Disabled group; today's value is the palette's Disabled `Link`, which neither control painted | `CHOICE` | no | **better: (a)**: the link is already LinkButton's (underline, pressed look), and a disabled link must look disabled; a grey label instead of a pale blue one |
| D11 | `link.label` colour, PRESSED L / D | `roles.link` | #2980b9 / #1d99f3 | (a) Kirigami `LinkButton`: **#14405c / #0e4d79**; (b) Qt rich text: unchanged | (a) templates/LinkButton.qml:66 `property color pressedColor: Qt.darker(normalColor)` (kirigami v6.31.0); `QColor::darker(200)` run in Qt 6.12.1 | `CHOICE` | yes today (the link); the darker colour would have to be derived | **better: (a)**, for the same reason; a pressed link darkens |
| D12 | `list.container` stroke colour L / D | `window_border` | #bcc0bf / #4d545b | **#c6c8c9 / #4c4e51** | breezestyle.cpp:3969 `frameOutlineColor(palette, mouseOver, hasFocus, opacity, mode)`, breezehelper.cpp:144 (breeze v6.8.2); measured M1 | `WRONG` | no | settled with the first row |
| D13 | `list.container` corners | `CORNER_RADIUS` | 5 | 5 as the outline's radius (the pen runs at 4.5, half a pen inside) | breezehelper.cpp:480-486 `radius = frameRadiusForNewPenWidth(radius, PenWidth::Frame)` on `strokedRect` (breeze v6.8.2). `platform-facts.md`'s 4.5 is the pen's centre line: another convention, not an error of the preset | `RIGHT` | no (geometry, no system setting) | none |
| D14 | `list.container` shadows | unstated (0.7.2's inherited `true`) | the toolkit's own shadow | **none**: `Shadows(None)` | breezehelper.cpp:475-501 draws one rounded rect (breeze v6.8.2); M1: the pixels beside the frame are the plain window | `WRONG` | no (geometry, no system setting) | none where the connector draws no list shadow; otherwise a shadow goes |
| D15 | `popover.panel` stroke | `popover_border` | #c2c5c9 / #474c51, 1 | the same | Popup.qml:50-51 (qqc2-desktop-style v6.31.0); `kirigami_lerp.tsv` | `FIXED ALREADY` | yes, derived | none |
| D16 | `progress_bar` padding | `PROGRESS_BAR_PADDING_*` | 0 | 0 | breezestyle.cpp:2333 (breeze v6.8.2) | `FIXED ALREADY` | no (geometry, no system setting) | none |
| D17 | `progress_bar.track` fill L / D | `roles.window.foreground_muted` (no constant; 0.7.2's inheritance) | #707d8a / #a1a9b1 | **#d2d3d5 / #3e4144** = WindowText at 0.2 x 0.7 over Window | breezestyle.cpp:6302 `alphaColor(palette.color(QPalette::WindowText), 0.2)`; breezehelper.cpp:1216 `overlayColors(bg, alphaColor(fg, 0.7))` (breeze v6.8.2). Measured M1 exactly | `WRONG` | yes, but to the wrong setting ([Colors:Window] ForegroundInactive); it should be derived from Window and WindowText | **the most visible one**: the empty part of every progress bar turns from a mid-grey text colour to a faint groove |
| D18 | `progress_bar.track` corners (and `fill`, unstated) | `corners(layout)`, 5 | 5 | **3** (pill: half of 6) | breezehelper.cpp:1211 `const qreal radius(0.5 * Metrics::ProgressBar_Thickness);` (breeze v6.8.2) | `WRONG` | no (geometry, no system setting) | on a 6 px groove a toolkit clamps 5 to 3, so little; stated wrong all the same |
| D19 | `progress_bar.track` shadows | `Shadows(None)` | none | none | breezehelper.cpp:1204-1219 (breeze v6.8.2) | `FIXED ALREADY` | no (geometry, no system setting) | none |
| D20 | `scrollbar.thumb` at rest | `scrollbar_thumb` | #cbcdcd / #46494b | the same | breezehelper.cpp:279, :1284 (breeze v6.8.2); docs/evidence/breeze-offscreen/2026-11-13 | `FIXED ALREADY` | yes, derived | none |
| D21 | `spinner.stroke_width` | `SPINNER_STROKE_WIDTH` | 2 | none: KDE's spinner is the rotating icon `process-working-symbolic`, a cog | BusyIndicator.qml:83 `source: "process-working-symbolic"`, :86 `RotationAnimator` (qqc2-desktop-style v6.31.0); the icon (breeze-icons v6.31.0 icons/status/22) is one filled path without a stroke | `NO SOURCE` | no (geometry, no system setting) | `SpinnerWidget::stroke_width` is a plain `f32`: it cannot be left unstated without a model change (`Option`), which is correct here; no measurement can give it |
| D22 | `spinner.min_diameter` | `SPINNER_MIN_DIAMETER` | 16 | none | BusyIndicator.qml:43-44 states only an implicit size, 2 x gridUnit, and no floor (v6.31.0) | `NO SOURCE` | no (geometry, no system setting) | as above: `Option` in the model, then unstated |
| D23 | `expander.header` fill, HOVER | `EXPANDER_HEADER_HOVER_BACKGROUND` | transparent | no fill | kcollapsiblegroupbox.cpp:153-182 (kwidgetsaddons v6.31.0) | `FIXED ALREADY` | no need | none |
| D24 | `expander.header` least height | `EXPANDER_HEADER_MIN_HEIGHT` | 40 | **20**, with a header padding of 2 above and below (unstated today): content height + 2 x 2, at least 20; 22 at the default font | kcollapsiblegroupbox.cpp:313 `sizeFromContents(QStyle::CT_CheckBox, …)` (v6.31.0); breezestyle.cpp:3310 `expandSize(size, 0, Metrics::CheckBox_FocusMarginWidth)`, :3313 `qMax(size.height(), int(Metrics::CheckBox_Size))`; breezemetrics.h:87-88 (breeze v6.8.2) | `WRONG` | no (geometry, no system setting) | expander headers shrink from 40 to 22 px |
| D25 | `toolbar.bar` fill and line, `card`, `slider.thumb` fill, `button.body` HOVER fill | `toolbar_background`, `toolbar_border`, `card_border`, `button_background` | as `platform-facts.md` | the same; the line is the bottom edge only | breezestyle.cpp:1341-1350 (breeze v6.8.2); DefaultCardBackground.qml:65-84 (kirigami v6.31.0); measured M2 (toolbar: #dee0e2, bottom row #b9bbbd, no side lines) | `FIXED ALREADY` | yes | none. The preset states the toolbar's line on its bottom edge only, as KDE draws it (B21; `toolbar()` draws it with `bottom_line` since 7a066f977, where it stated a uniform stroke on four sides) |
| D26 | `popover.panel` padding, above and below (and left and right) | `POPOVER_PADDING_VERTICAL`, `_HORIZONTAL` | 12 | **11**: 12 from the popup's outer edge, the 1 px border the outermost of them | Popup.qml:24 `padding: 12`, :46-51 (the bordered `background` fills the popup) (v6.31.0); the model counts padding from the stroke's inner edge (spec §2), as `CARD_PADDING_*` already does (8 - 1 = 7) | `WRONG` | no (geometry, no system setting) | 1 px less on each side |
| D27 | `checkbox.indicator` corners | `CORNER_RADIUS` (inherited) | 5 | **4.5** as the outline's radius: `CheckBox_Radius` 4 is the pen's centre line; core round 39: 4.5005, the path radius 4.0 probe FP recorded and half the 1.001 pen | breezemetrics.h:90 `CheckBox_Radius = Frame_FrameRadius - 1`; breezehelper.cpp:860-863 (pen on `strokedRect`) (breeze v6.8.2); `corner.py`: a 1.001 pen at centre radius 4 covers the pixels of a filled box of radius 4.5 (difference 249; 4.0: 995, 5.0: 1332) | `WRONG` | no (geometry, no system setting) | with the 16 px box (next table) the box looks as Breeze's; on today's 20 px box nearly nothing |
| D28 | `icons.theme`, dark | `DARK.icon_theme` | `breeze-dark` | (a) `breeze-dark`: what the Breeze Dark global theme writes; (b) `breeze`: the key's default where nothing is set | (a) plasma-workspace v6.8.2 lookandfeel/org.kde.breezedark/contents/defaults:5-8 `ColorScheme=BreezeDark … [kdeglobals][Icons] Theme=breeze-dark`; (b) khintssettings.cpp:92 (plasma-integration v6.8.2) | `CHOICE` | yes | **better: (a), today's value**: the dark preset is Breeze Dark, the global theme that sets both; cite (a) |
| D29 | `button.body` padding, above and below | `BUTTON_PADDING_VERTICAL` | 5.999 (core round 39; 6 before) | 6 (5.999 with the 1.001 pen: Breeze's integer less the stated width; probe FP recorded the pen 1.001 on a path 1.5015 inside the widget, the margin 1 and `stroke_inset` 0.5015, `reviews/design-pen-inset.md`) | breezestyle.cpp:3556 (+6), :3564 (+2); breezehelper.cpp:670-671 (-1.001 shadow inset, -1.001 pen) (breeze v6.8.2); measured M1: a 34 px button, visible box 32 = 18 + 2 x (6 + 1) | `RIGHT` | no (geometry, no system setting) | none; the horizontal 6 is right by the same sum |
| D30 | `menu.panel` stroke and corners L / D | unstated; connectors take `popover.panel`'s #c2c5c9 / #474c51 | unstated | **#c6c8c9 / #4c4e51, 1 px, corners 5** | breezestyle.cpp:4709 `auto outline(_helper->frameOutlineColor(palette));`, :4721; breezehelper.cpp:546-611 (breeze v6.8.2); measured docs/evidence/breeze-offscreen/2026-11-13/out_light.txt (left edge #c6c8c9) | `WRONG` | it should be derived, as `checkbox_frame` | the menu's fill is Qt Widgets', its frame Qt Quick's: up to five levels in a 1 px line. Needs the connectors to read `menu.panel`'s stroke first |
| D31 | `combo_box.field` shadow, the gap map's (5) | `Shadows(None)` | no shadow | **the push button's shadow**: 1 px down, no blur, black at 0.125; none while open, disabled or in an inactive window | breezestyle.cpp:7865 `renderButtonFrame(…)`; breezehelper.cpp:729 `if (isActiveWindow && !(flat \|\| down \|\| checked) && enabled)`, :1655 (the ring moved 1 down); breezehelper.h:88 `opacity = 0.125` (breeze v6.8.2). Measured M1: the row under a combo box is #d1d2d3 / #1c1f21, as under a button; under a disabled one the plain window | `WRONG` | no (geometry, no system setting) | a 1 px soft line under combo boxes, as under buttons (a layer: y 1, blur 0, #00000020) |
| D32 | `colors.caret`, the gap map's (8) | `caret: None`, so `window_foreground` | #232629 / #fcfcfc | the same: the field's text colour | qlineedit.cpp:1985 `p.setPen(pal.text().color());`, then QTextLayout::drawCursor fills with the pen (qtbase v6.12.0); Qt Quick: qquicktextinput.cpp:2023 `node->setCursor(cursorRectangle(), d->color)` (qtdeclarative v6.11.0). **Measured M1**: QLineEdit's and QTextEdit's caret #232629 / #fcfcfc | `RIGHT` | **yes, wrongly**: see the reader table | none in the preset; the source is [Colors:View] ForegroundNormal, equal here |
| D33 | `window.title_bar` fill, active, the gap map's (2) | `title_bar_background` | #e3e5e7 / #272c31 | **#dee0e2 / #292c30** = [Colors:Header] BackgroundNormal | kwin v6.8.2 src/decorations/decorationpalette.cpp:131-134 `if (KColorScheme::isColorSetSupported(m_colorSchemeConfig, KColorScheme::Header)) { m_colors.active = KColorScheme(QPalette::Normal, KColorScheme::Header, …`; breezedecoration.cpp:166 (breeze v6.8.2); BreezeLight.colors:59, BreezeDark.colors:60. [WM] is read only for a scheme without a Header group | `WRONG` | yes, from [WM], wrongly: see the reader table | the title bar takes the toolbar's colour, so the two join without a seam, as on Plasma |
| D34 | `window.title_bar` fill, inactive window | `title_bar_inactive_background` | #eff0f1 / #202428 | **#eff0f1 / #202326** = [Colors:Header][Inactive] BackgroundNormal | decorationpalette.cpp:133; kcolorscheme.cpp:346-351 (the `Inactive` subgroup) (v6.31.0); BreezeLight.colors:73, BreezeDark.colors:74 | `WRONG` | yes, from [WM] | light: none; dark: #202428 to #202326, hardly visible |
| D35 | `window.title` colour, inactive window | `title_bar_inactive_foreground` | #707d8a / #a1a9b1 | **#232629 / #fcfcfc** = [Colors:Header][Inactive] ForegroundNormal | decorationpalette.cpp:109-110 `m_colors.inactive.foreground().color()` (NormalText); breezedecoration.cpp:178; BreezeLight.colors:81, BreezeDark.colors:82; the inactive effects are off (`Enable=false`) | `WRONG` | yes, from [WM] | an inactive window's title is as dark (light) as the active one's: only the bar's fill changes. Read in the source, not measured on a KWin desktop |
| D36 | `colors.disabled_text`, the gap map's (7) | `disabled_text` | #a0a1a3 / #686a6c | the same | kcolorscheme.cpp:82-97, :381-391 (v6.31.0); rc1 `kde_effects.tsv` #232629 on #eff0f1, disabled: srgb(0.6265, 0.6329, 0.6392) = #a0a1a3; measured M1 (Qt's Disabled WindowText) | `RIGHT` | **yes, wrongly**: see the reader table | none in the preset |
| D37 | `typography.body.line_height` (and `caption`), the two line boxes | `line_height_px()` | 18.133 (body, 1.36 x 13.33), 14.507 (caption, 1.36 x 10.67) | **17.68** and **14.96**: the multiplier times the whole-pixel size (13, 11). **Corrected 2026-12-15:** the values are **18** and **15**, Qt's **text line** (`QTextLine::height()`), not 17.68 and 14.96: those are `QFontMetricsF::height()`, the unrounded sum of ascent and descent, at which Qt lays no line. Qt cuts the face's ascent and descent at the pixel size to 1/64 px each and rounds their sum up (qtbase v6.12.1 `qfontengine.cpp` `QFontEngine::initializeHeightMetrics`, `qfixed_p.h` `QFixed::fromReal`, `qtextlayout.cpp` `QTextLine::height()`), so a line is a whole number of logical pixels at every display scale: measured 2026-12-15 (PySide6 6.12.1, Breeze 6.8.4, offscreen, `QT_SCALE_FACTOR` 1 to 2) **15** at 8 pt, **18** at 10 pt, **22** at 12 pt, **25** at 13.5 pt and **16** for Hack 10 pt, a `QLabel` of three lines 54, a framed list's rows 24 (18 + 6, K150). A single-line field (`QLineEdit`, `QSpinBox`) takes `QFontMetrics::height()` instead, the rounded ascent plus the rounded descent: 18 at 10 pt, 19 at 10.5 pt where the text line is 20. On a system font Qt's line follows that face's own ascent and descent (K175); with hint style medium or full at scale 1 Qt rounds ascent and descent first (limits.md). Rule, values and widgets: kde-more.md K173 to K176 (`kde-measure/design-run-4/`) | measured M2: `QFontMetricsF(Noto Sans)` height 17.6875 at 10 pt, 14.96875 at 8 pt, 21.78 at 12 pt, 24.5 at 13.5 pt: each 1.36 x the rounded pixel size | `WRONG` | the same formula on a system font, so wrong there too | half a pixel; a label and a paragraph get one line box. Spec §4 says "before whole-pixel rounding": change it with the code |
| D38 | `list.highlight` stroke, SELECTED | unstated | unstated | **1 px in the selection fill's own colour** (#3daee9; hovered #44bfff; unfocused #c2e0f5 / #1b4155) | breezestyle.cpp:4881-4883 `QColor focusColor = color; … focusColor.setAlphaF(selected ? 1.0 : 0.8);` (breeze v6.8.2); measured docs/evidence/breeze-offscreen/2026-11-13/out_light.txt (edge #3daee9) | `WRONG` | it would follow the fill | egui stops drawing its own line round a selected row (parity exception `basic.table.row_2.text`) |
| D39 | `switch.track` off and `switch.thumb` stroke, HOVER and FOCUS_VISIBLE | no rule | the rest outline #cccfd2 / #4e5359 | **#3daee9** = [Colors:Button] DecorationHover; the on track keeps Highlight | SwitchIndicator.qml:30 `(indicator.control.hovered \|\| indicator.control.visualFocus) ? Kirigami.Theme.hoverColor : …`, :50, :78 (qqc2-desktop-style v6.31.0); BreezeLight.colors:33 | `WRONG` | it should follow the Button set's DecorationHover, which the reader does not read (it reads View's, equal in Breeze) | the switch answers the pointer: today it has no hover feedback on KDE. The 0.8.0 model can state it (rules for HOVER) |
| D40 | `switch.thumb` stroke, DISABLED | the enabled outline | #cccfd2 / #4e5359 | **#e2e2e2 / #34373b** | SwitchIndicator.qml:30, :78 from the Disabled group (v6.31.0); `switch_disabled_frame` holds the colour already | `WRONG` | no | the disabled handle's ring fades with the rest |
| D41 | `button.body` DEFAULT in an inactive window | `button()` does not read `window_active` | #d6ecf8 in #87c0dd / #2d4655 in #4882a1 | **the plain button**, #fcfcfc in #d1d1d2 / #292c30 in #535659 | breezehelper.cpp:700 `else if (isActiveWindow && defaultButton)` (breeze v6.8.2); measured M2: both windows, both schemes | `WRONG` | derived colours, the state missing | a background dialog's default button loses its tint |
| D42 | `list.row` content inset (issue #4's L4) | `LIST_ROW_MARGIN_*` + `LIST_ITEM_PADDING_*` + `LIST_TEXT_MARGIN` | 7 / 3 | 7 from a framed view's line too: the margin is 1 there, and the frame's second pixel is blank | breezehelper.cpp:1777-1780 `// Breeze frame has one extra white pixel … margins -= {1, isFirst ? 1 : 0, 1, 0}` (breeze v6.8.2); measured M2: text at 6 in a framed viewport that starts 1 inside the line, 7 in an unframed one; Measured 2026-12-15 (offscreen Breeze 6.8.4, Qt 6.12.1, light and dark, scales 1 and 2; a framed `QListView`, `QTableView` and `QTreeView`, focused and not; scratch-keep/todo_v0.8.3_correct-values/kde-measure/lists-tables/, `views_{light,dark}_x{1,2}.txt`, `analyse_*.txt`): the line is the outer pixel and the **second pixel is blank**, painted Base #ffffff / #141618 (x 1 and row 1; the viewport and the table's headers start at 2, so the blank stays Base beside the header's #fcfcfc / #292c30); the right and bottom ones near Base at scale 1 (#fdfeff, #fbfdff / #15181b, #161a1e beside the focused line), the right one exactly Base at scale 2, where line and blank are 2 device px each. Consistent with this row | `RIGHT` | no (geometry, no system setting) | none; that part of L4 is settled. A table's rows: the highlight covers the cell, text at 6 (M2) |
| D43 | `slider.thumb` outline, `tab` outline on the selected tab, `menu` and `list` hover, `list.header`, focus ring, `button` least height, dialog sizes, `menu.shortcut`, expander's `frame_enabled` | their constants | as `platform-facts.md` | the same | the citations the builder carries, re-read at breeze v6.8.2 | `FIXED ALREADY` | as the builder states | none |
| D44 | disabled opacity beside disabled colours | `DISABLED_OPACITY` | 1.0 | 1.0: Breeze recolours only | breezehelper.cpp:673 (the Disabled group), no `setOpacity` for a disabled control (breeze v6.8.2); qqc2's switch label alone has 0.6 | `RIGHT` | no setting | none |

## 2. Every remaining `(uncited)` value

One row per key; a key cited in both schemes is one row. A script matched the table against the builder: the builder's
100 `(uncited)` citations name 110 keys, 90 of them different, and the table holds exactly those 90.

| # | home | builder constant/function | value today | value the source gives | source | verdict | replaced by the system reader on a live desktop? | visible effect |
|---|---|---|---|---|---|---|---|---|
| U1 | `defaults.border.color` | `window_border` L, D | #bcc0bf / #4d545b | **#c6c8c9 / #4c4e51** | breezehelper.cpp:144, :331 (breeze v6.8.2); measured M1 | `WRONG` | no; to be derived | table 1, row D1 |
| U2 | `slider.disabled_fill_color` | `window_border` L, D | #bcc0bf / #4d545b | **no value fill**: #d9dcdd / #2a2b2e, the groove's | breezestyle.cpp:8071-8072 (breeze v6.8.2); measured M1 | `WRONG` | no | table 1, row D2 |
| U3 | `splitter.hover_color` | `window_border` L, D by the comment; the builder uses `checkbox_frame` | #c6c8c9 / #4c4e51 | separatorColor() | breezestyle.cpp:7584 (breeze v6.8.2) | `FIXED ALREADY` | yes | none; drop the comment |
| U4 | `input.background_color` | `view_background` L | #ffffff | [Colors:View] BackgroundNormal 255,255,255 | breezestyle.cpp:4077 `palette.color(QPalette::Base)`; kcolorscheme.cpp:672; BreezeLight.colors:115 (breeze v6.8.2); measured M1 | `RIGHT` | yes | none |
| U5 | `combo_box.open_border_color` | `selection_background` L, D | #3daee9 | Highlight while down | breezehelper.cpp:710-711 `penBrush = highlightColor;`; breezestyle.cpp:7860 (breeze v6.8.2); measured docs/evidence/breeze-offscreen/2026-11-18 | `RIGHT` | yes | none |
| U6 | `menu.active_text_color` | `selection_foreground` L, D | #ffffff / #fcfcfc | HighlightedText on a pressed item | breezestyle.cpp:6155 (breeze v6.8.2); BreezeLight.colors:95, BreezeDark.colors:96; measured docs/evidence/breeze-offscreen/2026-11-20 | `RIGHT` | yes | none |
| U7 | `menu.bar_hover_text_color` | `selection_foreground` L, D | #ffffff / #fcfcfc | HighlightedText on a hovered or open title | breezestyle.cpp:5929 `(useStrongFocus && (sunken \|\| selected)) ? QPalette::HighlightedText` (breeze v6.8.2); measured 2026-11-20 | `RIGHT` | yes | none |
| U8 | `slider.thumb_focus_border_color` | `accent` L, D | #3daee9 | focusColor() = [Colors:View] DecorationFocus | breezehelper.cpp:269-270, :89 (breeze v6.8.2); BreezeLight.colors:116, BreezeDark.colors:117 | `RIGHT` | yes | none |
| U9 | `menu.bar_open_background` | `accent` L, D | #3daee9 | focusColor() | breezestyle.cpp:5866-5867 (breeze v6.8.2); measured 2026-11-20 | `RIGHT` | yes | none |
| U10 | `combo_box.disabled_text_color` | `button_disabled_foreground` L, D | #a8a9aa / #6d6f72 | Disabled ButtonText | breezestyle.cpp:5791 (breeze v6.8.2); kcolorscheme.cpp:675; measured M1 (Qt's Disabled ButtonText) | `RIGHT` | no: frozen | none |
| U11 | `input.font.color` | `view_foreground` L, D | #232629 / #fcfcfc | [Colors:View] ForegroundNormal | qlineedit.cpp:1985 (qtbase v6.12.0); BreezeLight.colors:123, BreezeDark.colors:124 | `RIGHT` | yes | none |
| U12 | `checkbox.disabled_text_color` | `checkbox_disabled_foreground` L, D | #a0a1a3 / #686a6c | Disabled WindowText | breezestyle.cpp:5736 (`QPalette::WindowText`) (breeze v6.8.2); measured M1 (Qt's Disabled WindowText) | `RIGHT` | no: frozen | none |
| U13 | `input.disabled_text_color` | `view_disabled_foreground` L, D | #aaabac / #606263 | Disabled Text | qlineedit.cpp:1985; kcolorscheme.cpp:673; measured M1 (Qt's Disabled Text) | `RIGHT` | no: frozen | none |
| U14 | `tooltip.background_color` | `tooltip_background` L | #f7f7f7 | [Colors:Tooltip] BackgroundNormal 247,247,247 | breezestyle.cpp:4737 `palette.color(QPalette::ToolTipBase)`; BreezeLight.colors:101 (breeze v6.8.2); measured M1 | `RIGHT` | yes | none |
| U15 | `slider.thumb_hover_border_color` | `decoration_hover` L, D | #3daee9 | hoverColor() = [Colors:View] DecorationHover | breezehelper.cpp:262-263, :90 (breeze v6.8.2); measured docs/evidence/breeze-offscreen/2026-11-20/qt-fonts-widgets/out_widgets.txt | `RIGHT` | yes | none |
| U16 | `slider.disabled_track_color` | `slider_disabled` L, D | #dee0e2 / #2d3035 | **#d9dcdd / #2a2b2e** | breezestyle.cpp:8069-8072; breezehelper.cpp:1094 (breeze v6.8.2); measured M1 | `WRONG` | no | table 1, row D3 |
| U17 | `slider.disabled_thumb_color` | `slider_disabled` L, D | #dee0e2 / #2d3035 | **#f0f0f0 / #272a2e** | breezestyle.cpp:8122 (breeze v6.8.2); measured M1 | `WRONG` | no | table 1, row D4 |
| U18 | `tab.active_background` | `tab_selected_background` L (D is cited) | #eff0f1 | (a) #eff0f1, Window: a document-mode or stand-alone tab bar; (b) #f4f5f5, `mix(Window, Base, 0.3)`: a plain `QTabWidget` and Qt Quick | breezehelper.cpp:1463-1467 (breeze v6.8.2); measured M1: document mode #eff0f1 / #202326, plain QTabWidget #f4f5f5 / #1c1f22 with its pane the same | `CHOICE` | no: frozen | **better: (a), today's value**: the preset's tab bar stands on the window's fill and no model part is the pane, so (b) would leave the tab lighter than what it opens onto |
| U19 | `tab.active_text_color` | `tab_text` L, D | #232629 / #fcfcfc | WindowText | breezestyle.cpp:7073-7079 (breeze v6.8.2) | `RIGHT` | no: frozen (the rest label follows) | none |
| U20 | `tab.hover_text_color` | `tab_text` L, D | #232629 / #fcfcfc | WindowText | breezestyle.cpp:7073-7079 (breeze v6.8.2) | `RIGHT` | no: frozen | none |
| U21 | `sidebar.hover_background` | `sidebar_hover` L, D | #93cee9 / #2e4a5e, opaque | **#3daee94d** (Highlight at 0.3; over the sidebar's view #c4e6f8 / #204357) with a 1 px #3daee9cc outline | KDE's sidebars are item views: kfileplacesview.cpp:161 `drawPrimitive(QStyle::PE_PanelItemViewItem, …)` (kio v6.31.0), and Kirigami's delegates' DefaultListItemBackground.qml `elementType: "item"` (qqc2-desktop-style v6.31.0); breezestyle.cpp:4873-4874, :4883 (breeze v6.8.2); measured 2026-11-13, -11-20 | `WRONG` | no: frozen; it should follow Highlight as `list_row_hover` does | a hovered sidebar row gets as light as a hovered list row; today's opaque blue is twice as strong |
| U22 | `segmented_control.hover_background` | `segment_hover` L, D | #dee0e2 / #31363b | **#3daee933** by the tab bar proxy; no fill by `SegmentedButton` | breezehelper.cpp:1497 (breeze v6.8.2); SegmentedButton.qml:92-100 (kirigami-addons v1.10.0) | `CHOICE` | no: frozen | table 1, row D8 |
| U23 | `expander.arrow_color` | `expander_arrow` L, D | #232629 / #fcfcfc | **#424447 / #dbdbdc** | breezestyle.cpp:4466; breezehelper.cpp:38, :212 (breeze v6.8.2) | `WRONG` | no: frozen | table 1, row D9 |
| U24 | `dark.defaults.icon_theme` | `icon_theme` D | breeze-dark | breeze-dark (the global theme) or breeze (the key's default) | lookandfeel/org.kde.breezedark/contents/defaults:8 (plasma-workspace v6.8.2); khintssettings.cpp:92 | `CHOICE` | yes | keep; table 1, row D28 |
| U25 | `defaults.border.corner_radius` | `CORNER_RADIUS` | 5 | 5 | breezemetrics.h:42 `Frame_FrameRadius = 5` (breeze v6.8.2); units.cpp:46 `cornerRadius(5)` (kirigami v6.31.0) | `RIGHT` | no (geometry, no system setting) | none |
| U26 | `defaults.border.corner_radius_lg` | `CORNER_RADIUS_LG` | 8 | **5**: KDE has no larger radius; each surface the preset gives it to is 5 | window: breeze.h:29 `Frame_FrameRadius = 2.5` x `smallSpacing` 2, breezedecoration.cpp:875 (breeze v6.8.2); dialog: Dialog.qml:75 `Kirigami.Units.cornerRadius` = 5 (v6.31.0); menu: breezehelper.cpp:568 (breeze v6.8.2) | `WRONG` | no (geometry, no system setting) | window and dialog corners (and egui's menus) less round, 8 to 5 |
| U27 | `defaults.border.line_width` | `BORDER_WIDTH` | 1 | `PenWidth::Frame` 1.001, "slightly more than 1" against skew; probe FP (core round 39) recorded it on the push button, both tool buttons, the combo box field, the check box, the radio button, the scroll bar's and the slider's thumbs, the grooves and the progress bar, and a pen of 1.0 on the line edit, the text area, K162's framed view, the combo list, the group box, the menu, the tooltip, the list's and side bar's rows and the menu's and combo list's items; of the K215 parts recorded, 12 use 1.0 and 11 use 1.001: the default follows the 1.0 frames, the 1.001 parts state their own pen (`FRAME_PEN` for the frames) | breezemetrics.h:25 (breeze v6.8.2); `kde-measure/batch/frame-pen-rows.md` (recorded, scales 1 and 0.75) | `RIGHT` (the default; the 1.001 parts their own pen since round 39) | no (geometry, no system setting) | none |
| U28 | `defaults.border.opacity` | `BORDER_OPACITY` | 0.2 | 0.2 | kcolorscheme.cpp:532 `default_value = 0.2` (v6.31.0); breezehelper.cpp:105 (breeze v6.8.2) | `RIGHT` | no (geometry, no system setting) | none |
| U29 | `defaults.border.shadow_enabled` | `SHADOW_ENABLED` | true | true for menus, tooltips and windows | breezeshadowhelper.cpp:261, :267, :283 (menus, tooltips); breezestyle.cpp:4732-4734 (breeze v6.8.2) | `RIGHT` | no (geometry, no system setting) | none |
| U30 | `layout.widget_gap` | `WIDGET_GAP` | 6 | 6 | breezemetrics.h:47 `Layout_DefaultSpacing = 6`; breezestyle.cpp:761-764 (breeze v6.8.2); measured M1 (spacing 6) | `RIGHT` | no (geometry, no system setting) | none |
| U31 | `layout.container_margin` | `CONTAINER_MARGIN` | 6 | 6 | breezemetrics.h:46 `Layout_ChildMarginWidth = 6`; breezestyle.cpp:757 (breeze v6.8.2); measured M1 | `RIGHT` | no (geometry, no system setting) | none |
| U32 | `layout.window_margin` | `WINDOW_MARGIN` | 10 | 10 | breezemetrics.h:45 `Layout_TopLevelMarginWidth = 10`; breezestyle.cpp:751 (breeze v6.8.2); measured M1 | `RIGHT` | no (geometry, no system setting) | none |
| U33 | `layout.section_gap` | `SECTION_GAP` | 18 | no such constant in Breeze, KColorScheme or Kirigami's units. The nearest: Kirigami's FormLayout puts `largeSpacing * 2` = 16 above a textual section header | units.cpp:36-39 (kirigami v6.31.0; `gridUnit(18)` is a grid, not a section gap); FormLayout.qml:464 | `NO SOURCE` | no (geometry, no system setting) | leave it unstated (`None`, the field is an `Option`): the toolkit's own gap then applies. 16 is defensible if the gap is wanted. Stated as 16 since 2026-12-16 (core C15) |
| U34 | `button.border.padding.top` | `BUTTON_PADDING_VERTICAL` | 6 | 5.999 (Breeze's 6 less the 1.001 pen, the pen-inset ruling) | breezestyle.cpp:3556, :3564; breezehelper.cpp:670-671 (breeze v6.8.2); measured M1 | `RIGHT` | no (geometry, no system setting) | none |
| U35 | `checkbox.indicator_width` | `CHECKBOX_INDICATOR_SIZE` | 20 | **16**: `CheckBox_Size` 20 is the cell, the box (and the radio's circle) is drawn 2 inside it | breezehelper.cpp:843-845 `frameRect.adjust(2, 2, -2, -2);`, :995-997 (radio); breezemetrics.h:87 (breeze v6.8.2). **Measured M1**: the box and the circle span x 2..17, 16 x 16 | `WRONG` | no (geometry, no system setting) | check boxes and radio buttons shrink from 20 to 16 px: after the progress groove the most visible change. The dot (6) and the mark's pen (2) stay: they are sized from the drawn box |
| U36 | `checkbox.label_gap` | `CHECKBOX_LABEL_GAP` | 4 | **6** from the drawn box: 4 from the cell, whose edge is 2 further out (only together with the 16 px box) | breezestyle.cpp:2224 `Metrics::CheckBox_Size + Metrics::CheckBox_ItemSpacing` = 24; breezemetrics.h:89 (breeze v6.8.2); measured M1: the box ends at 18, the label starts at 24 (ink at 25) | `WRONG` | no (geometry, no system setting) | keeps the label where it is when the box shrinks; with `row` height unchanged the 2 px above and below are the control's own margin |
| U37 | `list.border.padding.top` | `LIST_ROW_MARGIN_VERTICAL` | 1 | 1 | breezemetrics.h:162-163 (breeze v6.8.2); measured 2026-11-20 (highlight 22 of 24) | `RIGHT` | no (geometry, no system setting) | none |
| U38 | `scrollbar.groove_width` | `SCROLLBAR_GROOVE_WIDTH` | 21 | 21 | breezemetrics.h:97; breezestyle.cpp:831 (breeze v6.8.2); measured 2026-11-13 | `RIGHT` | no (geometry, no system setting) | none |
| U39 | `scrollbar.thumb_width` | `SCROLLBAR_THUMB_WIDTH` | 8 | 8 | breezemetrics.h:98; breezestyle.cpp:6380-6382 (breeze v6.8.2); measured 2026-11-13 (columns 7..14) | `RIGHT` | no (geometry, no system setting) | none |
| U40 | `scrollbar.min_thumb_length` | `SCROLLBAR_MIN_THUMB_LENGTH` | 20 | 20 | breezemetrics.h:99; breezestyle.cpp:833 (breeze v6.8.2); measured 2026-11-13 | `RIGHT` | no (geometry, no system setting) | none |
| U41 | `scrollbar.overlay_mode` | `SCROLLBAR_OVERLAY` | false | false | measured M1, 2026-11-13: `SH_ScrollBar_Transient` 0 | `RIGHT` | no (geometry, no system setting) | none |
| U42 | `tooltip.border.padding.top` | `TOOLTIP_PADDING_VERTICAL` | 3 | 3: margin 1 + `ToolTip_FrameWidth` 3 from the edge, less the 1 px line | qtooltip.cpp:107 `setMargin(1 + … PM_ToolTipLabelFrameWidth …)` (qtbase v6.11.0); breezemetrics.h:148 (breeze v6.8.2); measured M1: 26 px tall for an 18 px line | `RIGHT` | no (geometry, no system setting) | none |
| U43 | `tooltip.max_width` | `TOOLTIP_MAX_WIDTH` | 300 | (a) Qt Quick: **264**, the text wrapped at `gridUnit * 14` = 252 + padding 6 a side; (b) Qt Widgets: none, plain text wraps only at the screen's width | (a) ToolTip.qml:78 `maxTextLength: Kirigami.Units.gridUnit * 14`, :33 `padding: 6` (qqc2-desktop-style v6.31.0); (b) qtooltip.cpp:155-158 (qtbase v6.11.0) | `CHOICE` | no (geometry, no system setting) | **better: (a) 264**: it is the only limit KDE publishes, and an application tooltip needs one; 300 has no source. Long tooltips wrap 36 px earlier |
| U44 | `input.min_height` | `INPUT_MIN_HEIGHT` | 32 | **28** as the floor: the line, at least 14, + 2 x 1 + 2 x 6; 32 is the size at the default font (line 18), as 0.7.2's button 32 was | qlineedit.cpp:668 `int h = qMax(fm.height(), qMax(14, iconSize - 2)) + 2 * QLineEditPrivate::verticalMargin` (qtbase v6.11.0); breezestyle.cpp:3347, breezemetrics.h:50 (breeze v6.8.2); measured M1: 32 at 10 pt | `WRONG` | no (geometry, no system setting) | none at the default font (the padding gives 18 + 12 + 2 = 32 for an 18 px line box); a smaller font gets a lower field. With line boxes of 17.68 a field may come out 31.68 high |
| U45 | `input.border.padding.top` | `INPUT_PADDING_VERTICAL` | 6 | 6: `LineEdit_FrameWidth` 6 + `verticalMargin` 1 - the line 1 | breezemetrics.h:50 (breeze v6.8.2); qlineedit_p.cpp:35 (qtbase v6.11.0); measured M1: 32 = 18 + 2 x (6 + 1) | `RIGHT` | no (geometry, no system setting) | none |
| U46 | `text_area.border.padding.top` | `TEXT_AREA_PADDING_VERTICAL` | 5 | 5: frame 2 + document margin 4 - the line 1 | breezemetrics.h:41; breezestyle.cpp:712 (breeze v6.8.2); the 4 and the result measured 2026-09-28 (platform-facts.md (§2.29)), not again here | `RIGHT` | no (geometry, no system setting) | none |
| U47 | `link.background_color` | `LINK_BACKGROUND` | transparent | none drawn | templates/LinkButton.qml:27-140: a `Label` without a background (kirigami v6.31.0) | `RIGHT` | no (geometry, no system setting) | none |
| U48 | `link.underline_enabled` | `LINK_DECORATION` | underline | underline while enabled | controls/LinkButton.qml:12 `font.underline: enabled` (kirigami v6.31.0); Qt rich text underlines too (measured M1) | `RIGHT` | no (geometry, no system setting) | none; a disabled link is not underlined there (table 4, B18) |
| U49 | `slider.track_height` | `SLIDER_TRACK_HEIGHT` | 6 | 6 | breezemetrics.h:125; breezestyle.cpp:3291 (breeze v6.8.2); measured M1 | `RIGHT` | no (geometry, no system setting) | none |
| U50 | `slider.thumb_diameter` | `SLIDER_THUMB_DIAMETER` | 20 | **18**: `Slider_ControlThickness` 20 is the cell, the handle is drawn 1 inside it | breezehelper.cpp:1176 `frameRect.adjust(1, 1, -1, -1);`; breezemetrics.h:126 (breeze v6.8.2). **Measured M1**, 2026-11-20: 18 px from edge to edge | `WRONG` | no (geometry, no system setting) | slider handles 2 px smaller, the switch's 18 px handle beside them equal, as in KDE |
| U51 | `slider.tick_mark_length` | `SLIDER_TICK_LENGTH` | 8 | 8 | breezemetrics.h:123; breezestyle.cpp:8013-8016 (breeze v6.8.2) (a 1 px line between two points 8 apart) | `RIGHT` | no (geometry, no system setting) | none |
| U52 | `slider.thumb_border_line_width` | `SLIDER_THUMB_BORDER_WIDTH` | 1 | 1.001 | breezehelper.cpp:1185 (breeze v6.8.2); measured M1 | `RIGHT` | no (geometry, no system setting) | none |
| U53 | `progress_bar.track_height` | `PROGRESS_BAR_TRACK_HEIGHT` | 6 | 6 | breezemetrics.h:116; breezestyle.cpp:2285 (breeze v6.8.2); measured M1 | `RIGHT` | no (geometry, no system setting) | none |
| U54 | `progress_bar.min_width` | `PROGRESS_BAR_MIN_WIDTH` | 6 | 6 | breezestyle.cpp:3731 `size.setWidth(qMax(size.width(), int(Metrics::ProgressBar_Thickness)));` (breeze v6.8.2) | `RIGHT` | no (geometry, no system setting) | none |
| U55 | `progress_bar.border.line_width` | `PROGRESS_BAR_BORDER_WIDTH` | 1 | 1.001 | breezehelper.cpp:1215 (breeze v6.8.2) | `RIGHT` | no (geometry, no system setting) | none |
| U56 | `progress_bar.border.padding.top` | `PROGRESS_BAR_PADDING_VERTICAL` | 0 | 0 | breezestyle.cpp:2333 (`rect.height()`) (breeze v6.8.2) | `RIGHT` | no (geometry, no system setting) | none |
| U57 | `splitter.divider_width` | `SPLITTER_DIVIDER_WIDTH` | 1 | 1 | breezemetrics.h:169; breezestyle.cpp:874 (breeze v6.8.2); measured M1 | `RIGHT` | no (geometry, no system setting) | none |
| U58 | `spinner.diameter` | `SPINNER_DIAMETER` | 36 | 36 = 2 x gridUnit 18 | BusyIndicator.qml:43-44 (qqc2-desktop-style v6.31.0); units.cpp:36 (kirigami v6.31.0) | `RIGHT` | no (geometry, no system setting) | none |
| U59 | `spinner.min_diameter` | `SPINNER_MIN_DIAMETER` | 16 | none | BusyIndicator.qml:43-44 | `NO SOURCE` | no (geometry, no system setting) | unstated is right; needs an `Option` in the model |
| U60 | `spinner.stroke_width` | `SPINNER_STROKE_WIDTH` | 2 | none: an icon, a filled cog | BusyIndicator.qml:83; breeze-icons v6.31.0 icons/status/22/process-working-symbolic.svg | `NO SOURCE` | no (geometry, no system setting) | unstated is right; needs an `Option` in the model |
| U61 | `menu.border.padding.right` | `MENU_ITEM_PADDING_RIGHT` | 27 | 27 = 4 + 20 + 2 + 1 | breezestyle.cpp:6053, :3659; breezemetrics.h:54, :58, :84 (breeze v6.8.2); measured 2026-11-20 | `RIGHT` | no (geometry, no system setting) | none |
| U62 | `menu.panel_padding_vertical` | `MENU_PANEL_PADDING_VERTICAL` | 3 | 3 = 4 less the 1 px line | breezestyle.cpp:649-651; breezemetrics.h:55 (breeze v6.8.2); measured 2026-11-13 | `RIGHT` | no (geometry, no system setting) | none |
| U63 | `menu.bar_padding_vertical` | `MENU_BAR_PADDING_VERTICAL` | 6 | 6 | breezemetrics.h:94; breezestyle.cpp:3598 (breeze v6.8.2); measured 2026-11-20 | `RIGHT` | no (geometry, no system setting) | none |
| U64 | `tab.min_width` | `TAB_MIN_WIDTH` | 80 | 80 | breezemetrics.h:131; breezestyle.cpp:3848 (breeze v6.8.2); measured M1 | `RIGHT` | no (geometry, no system setting) | none |
| U65 | `tab.min_height` | `TAB_MIN_HEIGHT` | 30 | 30 (34 for a static document bar) | breezemetrics.h:132-133; breezestyle.cpp:3815 (breeze v6.8.2); measured M1 | `RIGHT` | no (geometry, no system setting) | none |
| U66 | `tab.border.padding.top` | `TAB_PADDING_VERTICAL` | 4 | 4 | breezemetrics.h:129; breezestyle.cpp:824 (breeze v6.8.2) | `RIGHT` | no (geometry, no system setting) | none |
| U67 | `tab.active_indicator_width` | `TAB_INDICATOR_WIDTH` | 3 | 3 | breezemetrics.h:137; breezehelper.cpp:1473 (breeze v6.8.2); measured M1 (3 rows of #3daee9) | `RIGHT` | no (geometry, no system setting) | none |
| U68 | `tab.active_indicator_side` | `TAB_INDICATOR_SIDE` | Top | top for a North bar | breezehelper.cpp:1471-1481 (breeze v6.8.2); measured M1 | `RIGHT` | no (geometry, no system setting) | none |
| U69 | `toolbar.border.line_width` | `TOOLBAR_BORDER_WIDTH` | 1 | 1, the bottom edge | breezestyle.cpp:1349-1350 (breeze v6.8.2); measured M2 | `RIGHT` | no (geometry, no system setting) | none |
| U70 | `toolbar.border.padding.top` | `TOOLBAR_PADDING_VERTICAL` | 6 | 6 | breezemetrics.h:110; breezestyle.cpp:808 (breeze v6.8.2) | `RIGHT` | no (geometry, no system setting) | none |
| U71 | `status_bar.border.padding.top` | `STATUS_BAR_PADDING_TOP` | 3 | 3 | qstatusbar.cpp:437 `vbox->addSpacing(3);` (qtbase v6.11.0); measured M1 | `RIGHT` | no (geometry, no system setting) | none |
| U72 | `status_bar.border.padding.bottom` | `STATUS_BAR_PADDING_BOTTOM` | 2 | 2 | qstatusbar.cpp:472 (v6.11.0); measured M1 (23 = 3 + 18 + 2) | `RIGHT` | no (geometry, no system setting) | none |
| U73 | `status_bar.border.padding.left` | `STATUS_BAR_PADDING_LEFT` | 2 | 2 | qstatusbar.cpp:440 (v6.11.0); measured M1 | `RIGHT` | no (geometry, no system setting) | none |
| U74 | `popover.border.padding.top` | `POPOVER_PADDING_VERTICAL` | 12 | **11**: 12 from the outer edge, the 1 px border inside it | Popup.qml:24, :46-51 (v6.31.0); spec §2 (padding from the stroke's inner edge) | `WRONG` | no (geometry, no system setting) | 1 px |
| U75 | `switch.track_width` | `SWITCH_TRACK_WIDTH` | 36 | 36 | SwitchIndicator.qml:14-15 (v6.31.0); units.cpp:36 | `RIGHT` | no (geometry, no system setting) | none |
| U76 | `dialog.button_gap` | `DIALOG_BUTTON_GAP` | 6 | 6 | breezemetrics.h:47; breezestyle.cpp:762 (QDialogButtonBox's layout takes the style's spacing) (breeze v6.8.2); measured M1 (gap 6) | `RIGHT` | no (geometry, no system setting) | none |
| U77 | `dialog.button_order` | `DIALOG_BUTTON_ORDER` | PrimaryLeft | AcceptRole before RejectRole | khintssettings.cpp:115 `QDialogButtonBox::KdeLayout` (plasma-integration v6.8.2); qplatformdialoghelper.cpp:66-69 (qtbase v6.11.0); measured M1 (OK left of Cancel) | `RIGHT` | no (geometry, no system setting) | none |
| U78 | `dialog.border.padding.top` | `DIALOG_PADDING_VERTICAL` | 10 | 10 | breezemetrics.h:45; breezestyle.cpp:751 (breeze v6.8.2); measured M1 (button box at 10, 10) | `RIGHT` | no (geometry, no system setting) | none |
| U79 | `combo_box.min_width` | `COMBO_BOX_MIN_WIDTH` | 120 | no fixed least width: the text + 2 x 6 + 20 + 2 + 4 (Qt Widgets); Qt Quick's contents at least 75 | breezestyle.cpp:3367-3371 (breeze v6.8.2); qcombobox.cpp:594-606 (qtbase v6.11.0); ComboBox.qml:48 `let maxWidth = 75` (qqc2-desktop-style v6.31.0) | `NO SOURCE` | no (geometry, no system setting) | leave it unstated: a short combo box then is as narrow as its text (45 px for "a" at Noto Sans 10, kde-more.md K316, measured 2026-12-23; the 67 px for a one-letter item measured 2026-11-13 was not reproduced, its set-up not known) or as wide as the toolkit makes it. A floor, if one is wanted, from the one KDE number: 75 + 2 x 6 + 20 + 2 + 4 = 113, less the 2 px outside the visible frame, 111 (arithmetic; measured 2026-12-23 for Qt Quick's `ComboBox`, kde-more.md K316: 113 for a short text, its visible frame 111). Since 2026-12-16 (core C17) the room beside the text is stated, `combo_box.text_end_room` (K250); still no least width |
| U80 | `combo_box.min_height` | `COMBO_BOX_MIN_HEIGHT` | 32 | **30**: the arrow's 20 + 2 x 6 = 32 is the widget, the frame is drawn 1 inside it | breezestyle.cpp:3363 `qMax(size.height(), int(Metrics::MenuButton_IndicatorWidth))`, :3367; breezehelper.cpp:670 (breeze v6.8.2); measured M1: rows 1..30 of 32 | `WRONG` | no (geometry, no system setting) | a combo box 2 px lower than a push button (32) and than a text field (32), as in KDE |
| U81 | `combo_box.arrow_area_width` | `COMBO_BOX_ARROW_AREA_WIDTH` | 20 | 20 | breezemetrics.h:84; breezestyle.cpp:2996 (breeze v6.8.2) | `RIGHT` | no (geometry, no system setting) | none |
| U82 | `combo_box.border.padding.top` | `COMBO_BOX_PADDING_VERTICAL` | 6 | **5** inside the visible frame: (32 - 18) / 2 = 7 from the widget's edge, less the shadow's 1 and the line's 1 | breezestyle.cpp:3009; breezehelper.cpp:670-671 (breeze v6.8.2); qcombobox.cpp:633 (+2); measured M1: the same text row in a 32 px widget as a line edit's, the frame 1 further in | `WRONG` | no (geometry, no system setting) | with the least height above: 18 + 2 x 5 + 2 = 30 |
| U83 | `combo_box.border.padding.right` | `COMBO_BOX_PADDING_RIGHT` | 0 | 0: the label ends at the arrow's column | breezestyle.cpp:3009 `labelRect.adjust(frameWidth, frameWidth, 0, -frameWidth);` (breeze v6.8.2) | `RIGHT` | no (geometry, no system setting) | none |
| U84 | `segmented_control.segment_height` | `SEGMENT_MIN_HEIGHT` | 30 | 30 by the tab bar proxy; `SegmentedButton` sizes to its content with a padding of 6 | breezemetrics.h:132 (breeze v6.8.2); SegmentedButton.qml:43 (kirigami-addons v1.10.0) | `CHOICE` | no (geometry, no system setting) | **better: keep 30** while the widget's cells are the tab bar's |
| U85 | `card.border.padding.top` | `CARD_PADDING_VERTICAL` | 7 | 7 = 8 - 1 | templates/AbstractCard.qml:96 (kirigami v6.31.0); units.cpp:39; DefaultCardBackground.qml:65 | `RIGHT` | no (geometry, no system setting) | none |
| U86 | `expander.header_height` | `EXPANDER_HEADER_MIN_HEIGHT` | 40 | **20**, with 2 above and below | kcollapsiblegroupbox.cpp:313 (v6.31.0); breezestyle.cpp:3310-3313 (breeze v6.8.2) | `WRONG` | no (geometry, no system setting) | table 1, row D24 |
| U87 | `expander.arrow_icon_size` | `EXPANDER_ARROW_SIZE` | 10 | 10 | breezemetrics.h:37; breezehelper.cpp:1513 (breeze v6.8.2) | `RIGHT` | no (geometry, no system setting) | none |
| U88 | `expander.arrow_gap` | `EXPANDER_ARROW_GAP` | 9 | 9 = (20 - 10) / 2 + 4 | breezestyle.cpp:2224; breezehelper.cpp:1567 (breeze v6.8.2) | `RIGHT` | no (geometry, no system setting) | none |
| U89 | `expander.content_indent` | `EXPANDER_CONTENT_INDENT` | 20 | 20 | kcollapsiblegroupbox.cpp:314 `pixelMetric(QStyle::PM_IndicatorWidth)` (v6.31.0); breezestyle.cpp:852 (breeze v6.8.2) | `RIGHT` | no (geometry, no system setting) | none |
| U90 | `expander.frame_enabled` | `EXPANDER_FRAME_ENABLED` | false | false | kcollapsiblegroupbox.cpp:153-182 (v6.31.0): arrow and title only | `RIGHT` | no (geometry, no system setting) | none |

## 3. Reader values

The gap map's (2), (5), (7), (8), and what the reader and `lay_system_over` / `derive()` leave on Breeze's constants.

| # | home | builder constant/function | value today | value the source gives | source | verdict | replaced by the system reader on a live desktop? | visible effect |
|---|---|---|---|---|---|---|---|---|
| R1 | `window` title bar, active and inactive, `[WM]` (the gap map's (2)) | `os_colors()` in `native-theme/src/reader/kde.rs`; `lay_system_over` | [WM] activeBackground, activeForeground, inactiveBackground, inactiveForeground | **[Colors:Header]** BackgroundNormal / ForegroundNormal and **[Colors:Header][Inactive]** the same keys (a key the subgroup lacks: the Window set's, then KColorScheme's default), where the file has a `[Colors:Header]` group; [WM] only where it has none | kwin v6.8.2 decorationpalette.cpp:131-155; kcolorscheme.cpp:330-351 (v6.31.0) | `WRONG` | it is the reader | on every scheme with Header colours the title bar follows what KWin draws; a scheme that states only [WM] keeps today's |
| R2 | `combo_box` shadow (5) | none | not read | nothing to read: a preset value (table 1, D31) | breezehelper.cpp:729 (breeze v6.8.2) | `FIXED ALREADY` | no reader part | none: the item belongs to the preset |
| R3 | `colors.disabled_text` (7) | `roles()`: `view_foreground_muted.unwrap_or(disabled_text)` | [Colors:View] ForegroundInactive: #707d8a / #a1a9b1 on stock Breeze, where the preset says #a0a1a3 / #686a6c | **Disabled [Colors:Window] ForegroundNormal**: the fade 0.65 towards the background, then darken 0.1, with the scheme's own [ColorEffects:Disabled] amounts | kcolorscheme.cpp:30-97, :381-391 (v6.31.0); the arithmetic: rc1 `native-theme/src/platform/kde_effects.rs` and `tests/vectors/kde_effects.tsv`; measured M1 | `WRONG` | it is the reader | on every live KDE desktop disabled text is today as strong as secondary text; it becomes the lighter disabled grey |
| R4 | `colors.caret` (8) | `c.caret = focus.or(c.caret)` in `lay_system_over`; `lay_accent_over` | [Colors:View] DecorationFocus, #3daee9 | **[Colors:View] ForegroundNormal**, the text colour | qlineedit.cpp:1985 (qtbase v6.12.0); qquicktextinput.cpp:2023 (qtdeclarative v6.11.0); **measured M1** #232629 / #fcfcfc | `WRONG` | it is the reader | the live caret turns from blue to the text's colour; preset and reader agree |
| R5 | the disabled colours: button, combo box, view, link, check box, menu, switch, slider, toolbar button | `button_disabled_*`, `view_disabled_*`, `link_disabled`, `checkbox_disabled_*`, `disabled_text` (menu, switch, flat button), `switch_disabled_*`, `toolbar_button_disabled_foreground` | Breeze's constants under every scheme | derived from each set and [ColorEffects:Disabled], as (7) | as (7); 0.7.2 did not derive them either (`docs/todo.md`, *0.8.0's readers*) | `WRONG` | it is the reader | under a scheme that is not Breeze's, disabled controls keep Breeze's greys |
| R6 | `tab` fills, outline and selected text | `tab_background`, `tab_selected_background`, `tab_frame`, `tab_text` | Breeze's constants under every scheme | `Window.darker(120)`, `Window`, `mix(Window, WindowText, frameContrast)`, WindowText | breezehelper.cpp:1464-1468, :1496 (breeze v6.8.2); `qt_lighter`'s darker branch and `kcu_mix` are in the crate | `WRONG` | it is the reader | under a custom scheme the tab bar shows Breeze's greys on the user's window |
| R7 | `colors.window.border`, `tooltip` line, `expander.arrow`, `sidebar.item` HOVER, `segment` HOVER, grooves | no derivation | Breeze's constants | derived with the new preset values (tables 1, 2 and 4), each from settings the reader already gives | as their rows | `WRONG` | it is the reader | as their rows, on every scheme |
| R8 | `menu.icon` size | `MENU_ICON_SIZE` in `menu()` | 16, whatever the icon theme | the icon theme's `SmallDefault`, which the reader already reads into `IconSizes::small` | breezestyle.cpp:6090 `pixelMetric(PM_SmallIconSize, …)` (breeze v6.8.2); kstyle.cpp (frameworkintegration v6.31.0) | `WRONG` | it is the reader's value, unused | none with Breeze icons (16) |
| R9 | `toolbar.bar` fill | `replace(&mut c.toolbar_background, header_bg)` | the Header colour always | the window's colour where kwinrc's `[org.kde.kdecoration2]` `BorderSizeAuto` is false and `BorderSize` is neither None nor NoSides | breezestyle.cpp:1322 `hasHeaderColors() && _helper->shouldDrawToolsArea(widget)`; breezehelper.cpp:1904-1941 (breeze v6.8.2) | `WRONG` | it is the reader (kwinrc is not read) | only for users who set a window border size |
| R10 | the scheme where kdeglobals names none | `scheme()` by `kde_color_scheme()` | grey below 192, by the clean-room rule and its table | (the backlog's BT.601 luma below 128 is gone) | `tests/vectors/reader.kde_color_scheme.tsv`; not re-read upstream here | `FIXED ALREADY` | it is the reader | none |

## 4. Found on the way: cited or inherited values, and states without a rule

Not in the backlog and not marked `(uncited)`: most come from 0.7.2's inheritance rules, which a comment names and no
constant holds.

| # | home | builder constant/function | value today | value the source gives | source | verdict | replaced by the system reader on a live desktop? | visible effect |
|---|---|---|---|---|---|---|---|---|
| B1 | `slider.track` fill L / D | `roles.window.foreground_muted` | #707d8a / #a1a9b1 | **#d2d3d5 / #3e4144**, outlined WindowText at 0.2 (centred, 1 px), a pill (radius 3); no stroke and no corners are stated today. **Corrected 2026-12-15:** the line lies **inside** the groove, not centred on its edge: `Helper::renderSliderGroove` (breezehelper.cpp, breeze v6.8.4) moves the groove's rect in by 0.5 on every side (`baseRect.adjust(0.5, 0.5, -0.5, -0.5)`) before stroking its pen, `PenWidth::Frame` (1.001, breezemetrics.h), so the line covers the groove's outermost pixels and nothing outside them; K130 measured the groove at rows 7 to 12 of a 6 px `SC_SliderGroove` (kde-more.md), nothing painted outside | breezestyle.cpp:8069, :8091; breezehelper.cpp:1086-1095 (breeze v6.8.2). Measured M1 | `WRONG` | yes, the wrong setting | **very visible**: the unfilled groove turns from a text grey to a faint line |
| B2 | `slider.active_track` fill L / D | `roles.accent.fill` | #3daee9 | **#72c2eb / #3584ae** = Accent at 0.7 over Window (`progress_fill`), outlined #3daee933. **Corrected 2026-12-15:** the outline lies **inside** the filled part, not centred on its edge: `Helper::renderSliderGroove` (breezehelper.cpp, breeze v6.8.4) moves the groove's rect in by 0.5 on every side (`baseRect.adjust(0.5, 0.5, -0.5, -0.5)`) before stroking its pen, `PenWidth::Frame` (1.001, breezemetrics.h), so the line covers the groove's outermost pixels and nothing outside them; K130 measured the groove at rows 7 to 12 of a 6 px `SC_SliderGroove` (kde-more.md), nothing painted outside | breezestyle.cpp:8093; breezehelper.cpp:1094 (breeze v6.8.2). Measured M1, 2026-11-20 | `WRONG` | yes; to be derived as `progress_fill` | the filled groove softens to the progress bar's blue |
| B3 | `progress_bar.fill` stroke and corners | unstated | none | **#3daee933, centred, 1 px; radius 3**. **Corrected 2026-12-15:** the line lies **inside** the filled part's rect, not centred on its edge: `drawProgressBarContentsControl` draws the fill through `Helper::renderProgressBarGroove`, which (breezestyle.cpp, breezehelper.cpp, breeze v6.8.4) moves the rect in by 0.5 on every side (`baseRect.adjust(0.5, 0.5, -0.5, -0.5)`) before stroking its pen, `PenWidth::Frame` (1.001, breezemetrics.h), the same as `renderSliderGroove`, whose groove K130 measured at rows 7 to 12 of a 6 px `SC_SliderGroove` (kde-more.md), nothing painted outside | breezestyle.cpp:6291; breezehelper.cpp:1211-1217 (breeze v6.8.2); measured M1 (edge rows #84bcd9 / #457c99) | `WRONG` | to follow the accent | rounded ends and a soft edge on the fill |
| B4 | `combo_box.field` stroke L / D | `window_border` | #bcc0bf / #4d545b | **#d1d1d2 / #535659** = `button_frame`, `mix(Button, ButtonText, 0.2)` | breezehelper.cpp:705-706 through breezestyle.cpp:7865 (breeze v6.8.2). Measured M1 | `WRONG` | no; `button_frame` is derived | the combo box's line equals the button's beside it |
| B5 | `combo_box.field` padding, left | `COMBO_BOX_PADDING_LEFT` | 6 | **5**: the label 6 + 1 from the widget's edge, less 1 and 1 | breezestyle.cpp:3009, :5828 `editRect.adjusted(1, 0, -1, 0)`; breezehelper.cpp:670-671 (breeze v6.8.2); measured M1 (ink at 8, the letter's bearing 1) | `WRONG` | no (geometry, no system setting) | 1 px |
| B6 | `tooltip.panel` stroke L / D | `window_border` | #bcc0bf / #4d545b | **#cdcdce / #535659** = `mix(ToolTipBase, ToolTipText, 0.2)` | breezestyle.cpp:4738 (breeze v6.8.2). Measured M1 | `WRONG` | no; to be derived from the Tooltip set | a lighter tooltip edge in light |
| B7 | `tooltip.panel` padding, left and right | `TOOLTIP_PADDING_HORIZONTAL` | 3 | **4**: margin 4 + indent 1 (left), + 1 (right), less the line | qtooltip.cpp:107-110 `setIndent(1)`, :148 `QSize extra(1, 0);` (qtbase v6.11.0); measured M1: text starts 5 from the outer edge | `WRONG` | no (geometry, no system setting) | 1 px |
| B8 | `popover.panel` padding, left and right | `POPOVER_PADDING_HORIZONTAL` | 12 | **11** | as table 1, D26 (the same row, not counted again) | `WRONG` | no (geometry, no system setting) | 1 px |
| B9 | `spinner.color` L / D | `roles.accent.fill` | #3daee9 | **#232629 / #fcfcfc**: a symbolic icon in the text colour | BusyIndicator.qml:75-84: `Kirigami.Icon` without a `color` (v6.31.0); the icon's path is `class="ColorScheme-Text"`, `fill:currentColor` (breeze-icons v6.31.0); `platform-facts.md` §2.23 says the same | `WRONG` | yes, the accent; it should be the window's text | the spinner turns from blue to the text colour |
| B10 | `spinner.period_ms` | `None` | unstated | **2000** | BusyIndicator.qml:93 `duration: 2000`, "it doesn't make sense in this context" to scale it (v6.31.0); KBusyIndicatorWidget the same | `WRONG` | no (geometry, no system setting) | one turn in 2 s instead of the toolkit's own speed |
| B11 | `tab.tab` SELECTED, `menu.item`, `list.highlight` corners | `TAB_CORNER_RADIUS`, `MENU_ITEM_RADIUS`, `LIST_ROW_RADIUS` | 4.5 | **5** as the outline's radius: 4.5 is the pen's centre line | breezehelper.cpp:1482 and :382-400 (`strokedRect`, `frameRadius(PenWidth::Frame)`) (breeze v6.8.2); `corner.py`: centre radius 4.5 covers a filled box of radius 5 (difference 300; 4.5: 1131). `TOOLBAR_BUTTON_CORNER_RADIUS` already counts so; core round 39: the outline's radius is the path radius probe FP recorded plus the stated `stroke_inset` (`reviews/design-pen-inset.md`): the push button's, the tool buttons' and the combo field's 5.0015 (`FRAME_OUTLINE_RADIUS`, 4.5 + 0.5015), the recorded 1.0 frames', the list's and side bar's rows' and the menu's items' 5.0005 (`FRAME_RADIUS`, 4.5 + 0.5005), the combo list's hovered row's 4.9995 (4.4995 + 0.5), the selected tab's 5.0005 (probe G1: its 1.001 pen's path 0.5005 inside, radius 4.5); the tab's indicator and the parts not recorded keep 5 | `WRONG` | no (geometry, no system setting) | half a pixel; the preset's radii then use one convention |
| B12 | `menu_bar.item` corners | unstated | none | **4.5** (no pen, so the fill's own radius) | breezestyle.cpp:5872-5876 (breeze v6.8.2) | `WRONG` | no (geometry, no system setting) | hovered menu-bar titles get round corners |
| B13 | `button.body`, `combo_box.field` stroke, DISABLED L / D | the enabled outline | #d1d1d2 / #535659, #bcc0bf / #4d545b | **#e2e2e2 / #35383b** | breezehelper.cpp:705-706 from the Disabled group (breeze v6.8.2); measured M1 | `WRONG` | frozen with the other disabled colours | disabled buttons and combo boxes fade as a whole |
| B14 | `input.field`, `checkbox` and `radio.indicator` unchecked stroke, DISABLED L / D | the enabled outline | #bcc0bf / #4d545b, #c6c8c9 / #4c4e51 | **#d6d7d9 / #2d3033** | breezehelper.cpp:144, :856 from the Disabled group (breeze v6.8.2); measured M1 | `WRONG` | frozen | as above |
| B15 | `slider.thumb` stroke, DISABLED L / D | the enabled outline | #d1d1d2 / #535659 | **#e2e2e2 / #35383b** | breezehelper.cpp:250 from the Disabled group (breeze v6.8.2); measured M1 (antialiased #e1e1e1 / #35373a) | `WRONG` | frozen | as above |
| B16 | `window.frame` (and `dialog.panel`) stroke L / D | `window_border` | #bcc0bf / #4d545b | **#b9bbbd / #535659** active, **#c6c8c9 / #4c4e51** inactive = `mix(Header background, Text, frameContrast)` | breezedecoration.cpp:478-481 (breeze v6.8.2); a QDialog draws no frame of its own, its outline is the decoration's. Not measured on a desktop | `WRONG` | no; to be derived | the window's outline a little stronger in light |
| B17 | `toolbar.bar`, `menu_bar.bar` fill in an inactive window L / D | `toolbar()` does not read `window_active` | #dee0e2 / #292c30 | **#eff0f1 / #202326** = [Colors:Header][Inactive] | breezestyle.cpp:1341 (breeze v6.8.2); BreezeLight.colors:73, BreezeDark.colors:74; measured M2 (the line stays #b9bbbd / #535659) | `WRONG` | no: the reader does not read the subgroup | the tool bar of a background window joins the window's colour, as its title bar does |
| B18 | `link.label` decoration, DISABLED | underline | underline | **none** | controls/LinkButton.qml:12 (kirigami v6.31.0) | `WRONG` | no (geometry, no system setting) | with the LinkButton choice of table 1 |
| B19 | `status_bar.bar` stroke | four sides | 1 px on four sides | the top edge only, in separatorColor() | breezestyle.cpp:5313-5316 (breeze v6.8.2); measured M1 | `WRONG` | through `window_border` | none where a connector draws one edge (egui's `panel_edge`); gpui's and iced's status bars were not read for it |
| B20 | shadow geometry (the backlog: "no platform's geometry") | unstated | the toolkit's own | x 0, colour black: push button y 1, blur 0, 0.125; menu y 2, size 8, 0.3; popover y 4, size 8, 0.3; tooltip y 4, size 16, 0.2; card y 2, size 18, 0.05 (and a second, 1 px lower rectangle); dialog y 1, size 10, 0.3 | breezehelper.cpp:1655, breezehelper.h:88 (breeze v6.8.2); Menu.qml:136-139, Popup.qml:53-56, ToolTip.qml:107-110, Dialog.qml:77-81 (qqc2-desktop-style v6.31.0); DefaultCardBackground.qml:90-94 (kirigami v6.31.0) | `WRONG` | no (geometry, no system setting) | the model has `ShadowLayer`. `ShadowedRectangle.size` is Kirigami's own measure: whether it is a CSS blur radius was not read |
| B21 | `toolbar.bar` stroke and bottom padding (U69, U70's other sides) | `TOOLBAR_BORDER_WIDTH`, `TOOLBAR_PADDING_VERTICAL` | 1 px on four sides; padding 6 on all four | **the bottom edge only, 1 px**, on the bar's own last row inside the 6 px bottom margin; in the model's units (padding from the line's inner edge) **top 6, bottom 5, sides 6**: a bar of 6 + 34 + 5 + 1 = **46**. `ToolBar_ItemMargin` 6 + `ToolBar_FrameWidth` 0 on every side; the tool bar paints nothing (`CE_ToolBar` is `emptyControl`); the main window's `PE_Widget` draws the tools area's fill and its line at `rect.bottom()`, the lowest tool bar's last row (`toolsAreaRect`: `itemHeight += 1`) | qtoolbarlayout.cpp `QToolBarLayout::updateMarginAndSpacing` (qtbase v6.10.1); breezemetrics.h, breezestyle.cpp `Style::drawWidgetPrimitive`, breezetoolsareamanager.cpp `ToolsAreaManager::toolsAreaRect` (breeze v6.8.4); measured 2026-12-15 on `v0.8.3-checks:docs/evidence/breeze-offscreen/2026-12-15/widgets_{light,dark}.png` (x 600 and 30): fill rows 30-74, line row 75 (#b9bbbd / #535659), button rows 36-69 | `WRONG` | no (geometry, no system setting) | a line on all four sides of the bar, and a bar 1 px higher |
| B22 | `list.header` stroke and padding | unstated (`list_header_separator` fills `header_separator`, the line between columns) | none | **a 1 px line on the bottom edge only**, the section's own last row, in `list_header_separator`'s colour; padding **top 6, bottom 5, left 6, right 6** (from the line's inner edge), the label centred in the height: a header of 6 + 18 + 6 = **30** at Noto Sans 10, measured on the bold font's line (`sectionSizeFromContents` sets the font bold); no least height | qheaderview.cpp `QHeaderView::sectionSizeFromContents`, `sizeHint` (qtbase v6.10.1); breezestyle.cpp `Style::headerSectionSizeFromContents`, `drawHeaderSectionControl`, `headerLabelRect`, breezestyle.h `expandSize`, breezemetrics.h `Header_MarginWidth` 6 (breeze v6.8.4); measured 2026-12-15 on the same sheet: box 775,304,165 x 30, fill rows 304-332, line row 333 (#d1d2d2 / #535558) | `WRONG` | no (geometry, no system setting) | a header of the toolkit's own height without its line. The 18 follows from 30 - 12 at that size; at other sizes it is not settled, and the model's `header_label` is the regular body font |

## 5. Counts

- **(1) Disputed:** WRONG 22, RIGHT 6, NO SOURCE 2, CHOICE 4, FIXED ALREADY 10 (total 44).
- **(2) Uncited:** by key: WRONG 15, RIGHT 65, NO SOURCE 4, CHOICE 5, FIXED ALREADY 1 (total 90). By citation (100): RIGHT 71, WRONG 17, CHOICE 6, NO SOURCE 4, FIXED ALREADY + WRONG 2; the two
  mixed ones are the comment over `window_border` that names `slider.disabled_fill_color` and `splitter.hover_color`.
- (3) Reader: WRONG 8, RIGHT 0, NO SOURCE 0, CHOICE 0, FIXED ALREADY 2 (total 10). (4) Found on the way: WRONG 22, RIGHT 0, NO SOURCE 0, CHOICE 0, FIXED ALREADY 0 (total 22; B21 and B22 added 2026-12-15).
- The tables overlap: D1-D5, D8, D9, D21, D22, D24, D26, D28 and D29 are also rows of table 2.

Changes that belong together: the 16 px check box with its 6 px gap and 4.5 corners; the combo box's least height 30,
paddings 5, line and shadow; the slider's groove, fill, pill and 18 px handle; the progress bar's groove, outline and
radius. After `window_border` is corrected, the combo box, the tooltip, the window frame and the dialog need lines of
their own (B4, B6, B16), or they take the wrong one of three nearly equal greys.

## 6. `docs/platform-facts.md`, KDE cells that disagree with the source

| section, row | the cell says | the source says |
|---|---|---|
| §1.3.4 `CheckBox_Size`, `Slider_ControlThickness` | check box indicator size 20; slider thumb size 20 | both are cells: the drawn box is 16, the drawn handle 18 (U35, U50) |
| §2.1.3 `border.color` | (preset), derived from background | `mix(Window, WindowText, frameContrast)`, #c6c8c9 / #4c4e51 (D1) |
| §2.1.6 `border.corner_radius_lg` | (none), preset | no larger radius exists; the surfaces that use it are 5 |
| §2.2 `title_bar_background`, `title_bar_font.color`, `inactive_title_bar_background`, `inactive_title_bar_text_color` | `[WM]` | `[Colors:Header]` and `[Colors:Header][Inactive]` where the scheme has them, as both Breeze schemes do: #dee0e2 / #292c30, #232629 / #fcfcfc, #eff0f1 / #202326, #232629 / #fcfcfc (D33-D35) |
| §2.2 `border.color`, `border.corner_radius` | `[WM]` decoration colours; ← `corner_radius_lg` | `mix(Header background, Text, frameContrast)`; 5 (B16) |
| §2.4 `caret_color` | `[Colors:View] DecorationFocus` | the text colour, `[Colors:View] ForegroundNormal` (D32) |
| §2.4 `min_height` | (none), sizes to content | true, with a floor of 28 (U44) |
| §2.5 `indicator_width`, `label_gap`, `border.corner_radius` | 20, 4, ← 5 | 16, 6, 4.5 as the drawn box's (D27, U35, U36) |
| §2.6 `border.color`, `border.line_width` | (none), the popover's | a Qt Widgets menu's own: #c6c8c9 / #4c4e51, 1 (the `background_color` cell says it already) |
| §2.6 `background_color`, Qt Quick part | not read | `Kirigami.Theme.backgroundColor`, #eff0f1 / #202326 in the Window set, radius 5, 1 px `linearInterpolation(…)` line, shadow y 2, size 8, black 0.3 (Menu.qml:128-139, v6.31.0) |
| §2.6, §2.11, §2.15 `border.corner_radius` | 4.5 | the pen's centre line; 5 as the outline's radius, which is what the model rounds (a convention; say it in the cell) |
| §2.7 `border.color`, `border.padding_horizontal`, `max_width` | ← `defaults.border.color`, 3, (none) | `mix(ToolTipBase, ToolTipText, 0.2)` #cdcdce / #535659; 4; Qt Quick's 264 |
| §2.9 `fill_color`, `track_color`, `thumb_diameter` | ← accent, ← muted text, 20 | #72c2eb / #3584ae, #d2d3d5 / #3e4144, 18 |
| §2.10 `track_color`, `border.corner_radius`, `min_width` | ← muted text, ← 5, (none) | #d2d3d5 / #3e4144, 3, 6 |
| §2.12 `hover_background` | `[Colors:View] DecorationHover` blend | `Highlight` at 0.3 with a 0.8 outline, an item view's row |
| §2.14 `border.*` | ← the default border | the top edge only, separatorColor() |
| §2.16 `border.corner_radius`, `border.padding_*` | ← `corner_radius_lg`; 12 | 5 (Popup.qml:47); 11 inside the line |
| §2.24 `border.color`, `border.padding_*`, `min_height`, `border.shadow_enabled` | ← default, 6, (none), no shadow | `mix(Button, ButtonText, 0.2)`, 5 inside the visible line, a floor of 30, the push button's shadow |
| §2.25 | the tab bar as a proxy | kirigami-addons has a segmented control, `SegmentedButton` |
| §2.27 `header_height` | (none), content-sized | true, with a floor of 20 and 2 above and below |
| §2.28 `underline_enabled` | yes | while enabled |

## 7. What could not be verified, and other remarks

- **The title bar on a desktop.** KWin's colours (D33-D35, B16) are read in kwin's and Breeze's source; no KWin
  decoration was rendered. Settled by a window capture on Plasma with stock Breeze, active and inactive.
- **A step of one in 8 bits.** `compute.py`'s plain mix gives #2e3032 and #35383c for two dark disabled outlines where Qt,
  holding the disabled colours in 16 bits, painted #2d3033 and #35383b; the rows give what was painted. The same for the
  grooves (#d2d4d5 computed on the 8-bit inputs, #d2d3d5 painted). A builder that derives them has to keep the 16-bit
  intermediate (`kcu_overlay`, rc1's `kde_effects`) or state the painted values.
- **The segmented control, the sidebar's padding, the section gap, the spinner's ring and least size** have no value in
  Breeze, Kirigami or Qt: no measurement can give one.
- **The sidebar's own line**: which edge KDE's docked `GlobalDrawer` draws, and in what colour, was not found in
  GlobalDrawer.qml or OverlayDrawer.qml (v6.31.0); the preset's four-sided line stays unproved. A capture of System
  Settings would settle it.
- **The derived values the builder already cites** (the switch's tints, the popover's and the card's HSV line, the checked
  fills) were compared with their vector tables' inputs and the measured pixels where M1 shows them; the tables were not
  generated again.
- **Shadow geometry** (B20): the numbers are quoted; how Kirigami's shader turns `size` into a blur was not read.
- **qqc2 `CheckIndicator`, `ComboBox`, `ProgressBar` and `Slider`** are painted by the same Breeze code (`StyleItem`), so the box, the
  handle and the frame hold for Qt Quick too; only Qt Widgets was measured.
- The builder's comment over `window_border` names `splitter.hover_color`, which no longer reads it; the module text
  "An inactive window … has the `[WM]` inactive title bar and title colours" changes with D33-D35.

## 8. The measurements

Environment: breeze 6.8.4-1.1, plasma-integration 6.8.4-1.1, qt6-base 6.12.1-1.1, pyside6 6.12.1-1.1, KF 6.32.0;
`docs/evidence/breeze-offscreen/2026-12-01/run.sh`; `cfg-light/kdeglobals` sha256 af054447…, `cfg-dark/kdeglobals`
c7e850c6…, as `cfg_sha256.txt` there. Nothing was drawn on the desktop. The scripts and outputs (`probe.py` M1, `probe2.py` M2, `corner.py`, `out_*.txt`, `out2_*.txt`)
go to `docs/evidence/breeze-offscreen/2026-12-13/` with the first KDE task. The scripts are below
in full, the outputs in the lines the tables cite (a line is cut at 620 characters).

### M1, light

```text
[light] palette Disabled {'Window': '#e3e5e7', 'WindowText': '#a0a1a3', 'Base': '#f3f3f3', 'Text': '#aaabac', 'Button': '#f0f0f0', 'ButtonText': '#a8a9aa', 'Highlight': '#e3e5e7', 'HighlightedText': '#a0a1a3', 'Link': '#a3cae2', 'Accent': '#e3e5e7', 'ToolTipBase': '#f7f7f7', 'ToolTipText': '#232629'}
[light] layout margins window 10 10 spacing 6
[light] layout margins child 6 6
[light]    col at x 40 ['#eff0f1', '#d1d1d2', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#737577', '#d6d7d7', '#fcfcfc', '#cacbcb', '#2c2f31', '#272a2d', '#b2b3b4', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#d1d1d2', '#d1d2d3']
[light] check_off size 41 22 hint 41 22 row mid x0..: ['#eff0f1', '#eff0f1', '#c6c8c9', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc'] right: ['#47494d', '#383b3f', '#b9bbbd', '#eff0f1', '#eff0f1']
[light] check_on size 41 22 hint 41 22 row mid x0..: ['#eff0f1', '#eff0f1', '#3daee9', '#c2e4f6', '#b3d2e4', '#3e464b', '#232629', '#3e464c', '#b4d3e5', '#b4d3e5'] right: ['#47494d', '#383b3f', '#b9bbbd', '#eff0f1', '#eff0f1']
[light] check_off_dis size 41 22 hint 41 22 row mid x0..: ['#eff0f1', '#eff0f1', '#d6d7d9', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0'] right: ['#aeafb1', '#a8a9ac', '#dadbdd', '#eff0f1', '#eff0f1']
[light] combo size 150 32 hint 66 32 row mid x0..: ['#eff0f1', '#d1d1d2', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#5c5e60', '#2e3134'] right: ['#fcfcfc', '#fcfcfc', '#fcfcfc', '#d1d1d2', '#eff0f1']
[light]    col at x 40 ['#eff0f1', '#d1d1d2', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#d1d1d2', '#d1d2d3']
[light] combo_dis size 150 32 hint 66 32 row mid x0..: ['#eff0f1', '#e2e2e2', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#bbbcbc', '#abacad'] right: ['#f0f0f0', '#f0f0f0', '#f0f0f0', '#e2e2e2', '#eff0f1']
[light] button size 162 34 hint 162 34 row mid x0..: ['#eff0f1', '#d1d1d2', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc'] right: ['#fcfcfc', '#fcfcfc', '#fcfcfc', '#d1d1d2', '#eff0f1']
[light]    col at x 40 ['#eff0f1', '#d1d1d2', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#373a3c', '#e7e8e8', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#d1d1d2', '#d1d2d3']
[light] button_dis size 162 34 hint 162 34 row mid x0..: ['#eff0f1', '#e2e2e2', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0'] right: ['#f0f0f0', '#f0f0f0', '#f0f0f0', '#e2e2e2', '#eff0f1']
[light] edit size 150 32 hint 135 32 row mid x0..: ['#c6c8c9', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#5d5f61'] right: ['#ffffff', '#ffffff', '#ffffff', '#fefefe', '#c7c9ca']
[light] edit_dis size 150 32 hint 135 32 row mid x0..: ['#d6d7d9', '#f3f3f3', '#f3f3f3', '#f3f3f3', '#f3f3f3', '#f3f3f3', '#f3f3f3', '#f3f3f3', '#f3f3f3', '#bdbebf'] right: ['#f3f3f3', '#f3f3f3', '#f3f3f3', '#f3f3f3', '#d6d7d9']
[light] list size 200 60 hint 256 192 row mid x0..: ['#c6c8c9', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#ffffff'] right: ['#ffffff', '#ffffff', '#ffffff', '#fefefe', '#c7c9ca']
[light] hline size 200 3 hint -1 3 row mid x0..: ['#c6c8c9', '#c6c8c9', '#c6c8c9', '#c6c8c9', '#c6c8c9', '#c6c8c9', '#c6c8c9', '#c6c8c9', '#c6c8c9', '#c6c8c9'] right: ['#c6c8c9', '#c6c8c9', '#c6c8c9', '#c6c8c9', '#c6c8c9']
[light] link size 29 18 hint 29 18 row mid x0..: ['#eff0f1', '#5d9dc7', '#3385bc', '#3b8abe', '#3b8abe', '#3b8abe', '#3b8abe', '#2c82ba', '#a8c7dd', '#eff0f1'] right: ['#3b8abe', '#3b8abe', '#3084bb', '#76abcf', '#eff0f1']
[light] link_dis size 29 18 hint 29 18 row mid x0..: ['#eff0f1', '#5d9dc7', '#3385bc', '#3b8abe', '#3b8abe', '#3b8abe', '#3b8abe', '#2c82ba', '#a8c7dd', '#eff0f1'] right: ['#3b8abe', '#3b8abe', '#3084bb', '#76abcf', '#eff0f1']
[light] check_off indicator bbox x 2 17 y 3 18 label ink starts x 25
[light] radio_off indicator bbox x 2 17 y 3 18 label ink starts x 25
[light] check_on indicator bbox x 2 17 y 3 18 label ink starts x 25
[light] combo text any-ink bbox x 8 34 y 12 20
[light] edit text any-ink bbox x 9 35 y 12 20
[light] button text any-ink bbox x 10 151 y 13 21
[light] slider groove col at 20 [(7, '#84bcd9'), (8, '#72c2eb'), (9, '#72c2eb'), (10, '#72c2eb'), (11, '#72c2eb'), (12, '#84bcd9')]
[light] slider groove col at 170 [(7, '#babdbe'), (8, '#d2d3d5'), (9, '#d2d3d5'), (10, '#d2d3d5'), (11, '#d2d3d5'), (12, '#babdbe')]
[light] slider handle row ['#72c2eb', '#72c2eb', '#72c2eb', '#72c2eb', '#72c2eb', '#cfd1d3', '#fafafa', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fcfcfc', '#fafafa', '#d2d2d3', '#c1c2c3', '#d2d3d5', '#d2d3d5', '#d2d3d5', '#d2d3d5']
[light] slider_dis groove col at 20 [(7, '#d6d8da'), (8, '#d9dcdd'), (9, '#d9dcdd'), (10, '#d9dcdd'), (11, '#d9dcdd'), (12, '#d6d8da')]
[light] slider_dis groove col at 170 [(7, '#d6d8da'), (8, '#d9dcdd'), (9, '#d9dcdd'), (10, '#d9dcdd'), (11, '#d9dcdd'), (12, '#d6d8da')]
[light] slider_dis handle row ['#d9dcdd', '#d9dcdd', '#d9dcdd', '#d9dcdd', '#d9dcdd', '#e1e1e1', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#f0f0f0', '#e1e2e2', '#c6c9ca', '#d9dcdd', '#d9dcdd', '#d9dcdd', '#d9dcdd']
[light] progress groove col at 20 [(10, '#84bcd9'), (11, '#72c2eb'), (12, '#72c2eb'), (13, '#72c2eb'), (14, '#72c2eb'), (15, '#84bcd9')]
[light] progress groove col at 170 [(10, '#babdbe'), (11, '#d2d3d5'), (12, '#d2d3d5'), (13, '#d2d3d5'), (14, '#d2d3d5'), (15, '#babdbe')]
[light] caret QLineEdit colours {'#ffffff': 256, '#232629': 16} row y16 ['#58b3e3', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#232629', '#ffffff', '#ffffff', '#ffffff', '#ffffff', '#ffffff']
[light] caret QTextEdit colours {'#ffffff': 322, '#232629': 18}
[light] tooltip size 68 26 row ['#cdcdce', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#5b5d5f', '#2e3134'] col at 20 ['#cdcdce', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#36393b', '#e3e4e4', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f7f7f7', '#f6f6f6', '#fecdcdce']
[light] tabwidget doc False tab0 (0, 0, 80, 30) tab1 (80, 0, 80, 30) bar pos (1, 0) col tab0 x=12 ['#3daee9', '#3daee9', '#3daee9', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5'] row y=10 ['#eff0f1', '#cacbcc', '#f4f5f5', '#f4f5f5', '#f4f5f5', '#f4f5f5']
[light]    tab1 fill #c7c8c9 pane #f4f5f5 bar bg right #eff0f1
[light] tabwidget doc True tab0 (0, 0, 80, 30) tab1 (80, 0, 80, 30) bar pos (0, 0) col tab0 x=12 ['#3daee9', '#3daee9', '#3daee9', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1'] row y=10 ['#c6c8c9', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1']
[light]    tab1 fill #c7c8c9 pane #eff0f1 bar bg right #eff0f1
[light] statusbar rect (0, 177, 300, 23) label (2, 3, 7, 18) col ['#eff0f1', '#c6c8c9', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1'] last ['#eff0f1', '#eff0f1', '#eff0f1'] left ['#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1']
[light] PM splitter 1 tooltip frame 3 SH_DialogButtonLayout 2 SH_ScrollBar_Transient 0
[light] dialog bb (10, 10, 180, 34) ok (6, 0, 84, 34) cancel (96, 0, 84, 34) gap 6
```

### M1, dark

```text
[dark] palette Disabled {'Window': '#1f2124', 'WindowText': '#686a6c', 'Base': '#131517', 'Text': '#606263', 'Button': '#272a2e', 'ButtonText': '#6d6f72', 'Highlight': '#1f2124', 'HighlightedText': '#686a6c', 'Link': '#164160', 'Accent': '#1f2124', 'ToolTipBase': '#292c30', 'ToolTipText': '#fcfcfc'}
[dark] layout margins window 10 10 spacing 6
[dark] layout margins child 6 6
[dark]    col at x 40 ['#202326', '#535659', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#aeafb1', '#4e5054', '#292c30', '#5a5c5f', '#f4f4f4', '#f8f8f8', '#717376', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#535659', '#1c1f21']
[dark] check_off size 41 22 hint 41 22 row mid x0..: ['#202326', '#202326', '#4c4e51', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30'] right: ['#d6d6d7', '#e4e5e5', '#5a5c5e', '#202326', '#202326']
[dark] check_on size 41 22 hint 41 22 row mid x0..: ['#202326', '#202326', '#3daee9', '#2f5368', '#426376', '#dae0e4', '#fcfcfc', '#d9dfe3', '#416275', '#416275'] right: ['#d6d6d7', '#e4e5e5', '#5a5c5e', '#202326', '#202326']
[dark] check_off_dis size 41 22 hint 41 22 row mid x0..: ['#202326', '#202326', '#2d3033', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e'] right: ['#5c5d60', '#606365', '#333638', '#202326', '#202326']
[dark] combo size 150 32 hint 66 32 row mid x0..: ['#202326', '#535659', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#c5c6c7', '#f1f1f1'] right: ['#292c30', '#292c30', '#292c30', '#535659', '#202326']
[dark]    col at x 40 ['#202326', '#535659', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#535659', '#1c1f21']
[dark] combo_dis size 150 32 hint 66 32 row mid x0..: ['#202326', '#35383b', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#5a5d60', '#696b6e'] right: ['#272a2e', '#272a2e', '#272a2e', '#35383b', '#202326']
[dark] button size 162 34 hint 162 34 row mid x0..: ['#202326', '#535659', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30'] right: ['#292c30', '#292c30', '#292c30', '#535659', '#202326']
[dark]    col at x 40 ['#202326', '#535659', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#e9e9e9', '#3d4043', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#535659', '#1c1f21']
[dark] button_dis size 162 34 hint 162 34 row mid x0..: ['#202326', '#35383b', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e'] right: ['#272a2e', '#272a2e', '#272a2e', '#35383b', '#202326']
[dark] edit size 150 32 hint 135 32 row mid x0..: ['#4c4e51', '#141618', '#141618', '#141618', '#141618', '#141618', '#141618', '#141618', '#141618', '#bfc0c0'] right: ['#141618', '#141618', '#141618', '#151719', '#4b4d50']
[dark] edit_dis size 150 32 hint 135 32 row mid x0..: ['#2d3033', '#131517', '#131517', '#131517', '#131517', '#131517', '#131517', '#131517', '#131517', '#4c4e4f'] right: ['#131517', '#131517', '#131517', '#141618', '#2c2f32']
[dark] list size 200 60 hint 256 192 row mid x0..: ['#4c4e51', '#141618', '#141618', '#141618', '#141618', '#141618', '#141618', '#141618', '#141618', '#141618'] right: ['#141618', '#141618', '#141618', '#151719', '#4b4d50']
[dark] hline size 200 3 hint -1 3 row mid x0..: ['#4c4e51', '#4c4e51', '#4c4e51', '#4c4e51', '#4c4e51', '#4c4e51', '#4c4e51', '#4c4e51', '#4c4e51', '#4c4e51'] right: ['#4c4e51', '#4c4e51', '#4c4e51', '#4c4e51', '#4c4e51']
[dark] link size 29 18 hint 29 18 row mid x0..: ['#202326', '#1d7abd', '#1e93e9', '#1d8ee0', '#1d8ee0', '#1d8ee0', '#1d8ee0', '#1e98f0', '#1e4d70', '#202326'] right: ['#1d8ee0', '#1d8ee0', '#1d94ea', '#1e6ca4', '#202326']
[dark] link_dis size 29 18 hint 29 18 row mid x0..: ['#202326', '#1d7abd', '#1e93e9', '#1d8ee0', '#1d8ee0', '#1d8ee0', '#1d8ee0', '#1e98f0', '#1e4d70', '#202326'] right: ['#1d8ee0', '#1d8ee0', '#1d94ea', '#1e6ca4', '#202326']
[dark] check_off indicator bbox x 2 17 y 3 18 label ink starts x 25
[dark] radio_off indicator bbox x 2 17 y 3 18 label ink starts x 25
[dark] check_on indicator bbox x 2 17 y 3 18 label ink starts x 25
[dark] combo text any-ink bbox x 8 34 y 12 20
[dark] edit text any-ink bbox x 9 35 y 12 20
[dark] button text any-ink bbox x 10 151 y 13 21
[dark] slider groove col at 20 [(7, '#457c99'), (8, '#3584ae'), (9, '#3584ae'), (10, '#3584ae'), (11, '#3584ae'), (12, '#457c99')]
[dark] slider groove col at 170 [(7, '#585a5c'), (8, '#3e4144'), (9, '#3e4144'), (10, '#3e4144'), (11, '#3e4144'), (12, '#585a5c')]
[dark] slider handle row ['#3584ae', '#3584ae', '#3584ae', '#3584ae', '#3584ae', '#51565a', '#2b2e32', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#2b2e33', '#515558', '#383b3e', '#3e4144', '#3e4144', '#3e4144', '#3e4144']
[dark] slider_dis groove col at 20 [(7, '#333438'), (8, '#2a2b2e'), (9, '#2a2b2e'), (10, '#2a2b2e'), (11, '#2a2b2e'), (12, '#333438')]
[dark] slider_dis groove col at 170 [(7, '#333438'), (8, '#2a2b2e'), (9, '#2a2b2e'), (10, '#2a2b2e'), (11, '#2a2b2e'), (12, '#333438')]
[dark] slider_dis handle row ['#2a2b2e', '#2a2b2e', '#2a2b2e', '#2a2b2e', '#2a2b2e', '#35373a', '#272b2f', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#272a2e', '#282b2f', '#35373a', '#27272a', '#2a2b2e', '#2a2b2e', '#2a2b2e', '#2a2b2e']
[dark] progress groove col at 20 [(10, '#457c99'), (11, '#3584ae'), (12, '#3584ae'), (13, '#3584ae'), (14, '#3584ae'), (15, '#457c99')]
[dark] progress groove col at 170 [(10, '#585a5c'), (11, '#3e4144'), (12, '#3e4144'), (13, '#3e4144'), (14, '#3e4144'), (15, '#585a5c')]
[dark] caret QLineEdit colours {'#141618': 256, '#fcfcfc': 16} row y16 ['#409bcb', '#141618', '#141618', '#141618', '#141618', '#141618', '#141618', '#141618', '#fcfcfc', '#141618', '#141618', '#141618', '#141618', '#141618']
[dark] caret QTextEdit colours {'#141618': 322, '#fcfcfc': 18}
[dark] tooltip size 68 26 row ['#535659', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#c5c6c7', '#f1f1f1'] col at 20 ['#535659', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#e9e9e9', '#3d4043', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#2a2c30', '#fe525558']
[dark] tabwidget doc False tab0 (0, 0, 80, 30) tab1 (80, 0, 80, 30) bar pos (1, 0) col tab0 x=12 ['#3daee9', '#3daee9', '#3daee9', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22'] row y=10 ['#202326', '#494b4d', '#1c1f22', '#1c1f22', '#1c1f22', '#1c1f22']
[dark]    tab1 fill #1b1d20 pane #1c1f22 bar bg right #202326
[dark] tabwidget doc True tab0 (0, 0, 80, 30) tab1 (80, 0, 80, 30) bar pos (0, 0) col tab0 x=12 ['#3daee9', '#3daee9', '#3daee9', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326', '#202326'] row y=10 ['#4c4e51', '#202326', '#202326', '#202326', '#202326', '#202326']
[dark]    tab1 fill #1b1d20 pane #202326 bar bg right #202326
[dark] statusbar rect (0, 177, 300, 23) label (2, 3, 7, 18) col ['#202326', '#4c4e51', '#202326', '#202326', '#202326', '#202326'] last ['#202326', '#202326', '#202326'] left ['#202326', '#202326', '#202326', '#202326']
[dark] PM splitter 1 tooltip frame 3 SH_DialogButtonLayout 2 SH_ScrollBar_Transient 0
[dark] dialog bb (10, 10, 180, 34) ok (6, 0, 84, 34) cancel (96, 0, 84, 34) gap 6
```

### M2

```text
[light] font 8 height 14.96875 lineSpacing 14.96875 int height 15 pixel 96.0 18
[light] font 10 height 17.6875 lineSpacing 17.6875 int height 18 pixel 96.0 18
[light] font 12 height 21.78125 lineSpacing 21.78125 int height 22 pixel 96.0 18
[light] font 13.5 height 24.5 lineSpacing 24.5 int height 24 pixel 96.0 18
[light] list framed frameShape StyledPanel frameWidth 2 row0 (0, 0, 276, 24) row1 (0, 24, 276, 24) highlight x 2 273 y 25 45 ink x 7 ink y 32 40 viewport w 276
[light] list noframe frameShape NoFrame frameWidth 0 row0 (0, 0, 280, 25) row1 (0, 25, 280, 24) highlight x 3 276 y 26 46 ink x 8 ink y 33 41 viewport w 280
[light] table frameShape StyledPanel frameWidth 2 row0 (0, 0, 99, 29) row1 (0, 30, 99, 29) highlight x 0 98 y 30 58 ink x 7 ink y 40 48 viewport w 255
[light] default active True #87c0dd #d6ecf8
[light] default in inactive window False #d1d1d2 #fcfcfc shadow row #eff0f1
[light] tools area col x=150 ['#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#dee0e2', '#b9bbbd', '#eff0f1', '#eff0f1', '#eff0f1', '#eff0f1'] row y=10 ['#dee0e2', '#dee0e2', '#dee0e2'] ['#dee0e2', '#dee0e2', '#dee0e2'] tb (0, 
[light] tools area inactive False #eff0f1 edge #b9bbbd
[dark] font 8 height 14.96875 lineSpacing 14.96875 int height 15 pixel 96.0 18
[dark] font 10 height 17.6875 lineSpacing 17.6875 int height 18 pixel 96.0 18
[dark] font 12 height 21.78125 lineSpacing 21.78125 int height 22 pixel 96.0 18
[dark] font 13.5 height 24.5 lineSpacing 24.5 int height 24 pixel 96.0 18
[dark] list framed frameShape StyledPanel frameWidth 2 row0 (0, 0, 276, 24) row1 (0, 24, 276, 24) highlight x 2 273 y 25 45 ink x 7 ink y 32 40 viewport w 276
[dark] list noframe frameShape NoFrame frameWidth 0 row0 (0, 0, 280, 25) row1 (0, 25, 280, 24) highlight x 3 276 y 26 46 ink x 8 ink y 33 41 viewport w 280
[dark] table frameShape StyledPanel frameWidth 2 row0 (0, 0, 99, 29) row1 (0, 30, 99, 29) highlight x 0 98 y 30 58 ink x 7 ink y 40 48 viewport w 255
[dark] default active True #4882a1 #2d4655
[dark] default in inactive window False #535659 #292c30 shadow row #202326
[dark] tools area col x=150 ['#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#292c30', '#535659', '#202326', '#202326', '#202326', '#202326'] row y=10 ['#292c30', '#292c30', '#292c30'] ['#292c30', '#292c30', '#292c30'] tb (0, 0
[dark] tools area inactive False #202326 edge #535659
```

### `probe.py` (M1)

```python
import sys
from PySide6.QtCore import Qt, QPoint, QRect, QTimer, QEventLoop, QSize
from PySide6.QtGui import QImage, QPainter, QPalette, QColor, QFontMetricsF
from PySide6.QtWidgets import *
from PySide6.QtTest import QTest
S=sys.argv[1]
app=QApplication(sys.argv[:1])
def out(*a): print(f"[{S}]",*a,flush=True)
def wait(ms):
    l=QEventLoop(); QTimer.singleShot(ms,l.quit); l.exec()
def hx(c): return c.name() if c.alpha()==255 else c.name(QColor.NameFormat.HexArgb)
def px(im,x,y): return hx(im.pixelColor(x,y))
def row(im,y,a,b): return [px(im,x,y) for x in range(a,b)]
def col(im,x,a,b): return [px(im,x,y) for y in range(a,b)]
st=app.style(); out("style",st.metaObject().className(),"platform",app.platformName())
p=app.palette()
for g in (QPalette.Active,QPalette.Inactive,QPalette.Disabled):
    out("palette",g.name,{r.name:hx(p.color(g,r)) for r in (QPalette.Window,QPalette.WindowText,QPalette.Base,QPalette.Text,QPalette.Button,QPalette.ButtonText,QPalette.Highlight,QPalette.HighlightedText,QPalette.Link,QPalette.Accent,QPalette.ToolTipBase,QPalette.ToolTipText)})
w=QWidget(); lay=QVBoxLayout(w)
out("layout margins window",lay.contentsMargins().left(),lay.contentsMargins().top(),"spacing",lay.spacing())
child=QWidget(w); cl=QVBoxLayout(child); out("layout margins child",cl.contentsMargins().left(),cl.contentsMargins().top())
ws={}
def add(n,x): ws[n]=x; lay.addWidget(x,0,Qt.AlignLeft); return x
first=add("first",QPushButton("focus holder"))
add("check_off",QCheckBox("Hx")); c=add("check_on",QCheckBox("Hx")); c.setChecked(True)
add("radio_off",QRadioButton("Hx")); r=add("radio_on",QRadioButton("Hx")); r.setChecked(True)
for n in ("check_off_dis","check_on_dis"):
    x=add(n,QCheckBox("Hx")); x.setChecked("on" in n); x.setEnabled(False)
cb=add("combo",QComboBox()); cb.addItems(["HHH"]); cb.setFixedWidth(150)
cbd=add("combo_dis",QComboBox()); cbd.addItems(["HHH"]); cbd.setFixedWidth(150); cbd.setEnabled(False)
b=add("button",QPushButton("HHHHHHHHHHHHHHH")); bd=add("button_dis",QPushButton("HHHHHHHHHHHHHHH")); bd.setEnabled(False)
le=add("edit",QLineEdit("HHH")); le.setFixedWidth(150); led=add("edit_dis",QLineEdit("HHH")); led.setFixedWidth(150); led.setEnabled(False)
pb=add("progress",QProgressBar()); pb.setTextVisible(False); pb.setRange(0,100); pb.setValue(50); pb.setFixedWidth(200)
for n in ("slider","slider_dis"):
    s=add(n,QSlider(Qt.Horizontal)); s.setRange(0,100); s.setValue(50); s.setFixedWidth(200)
s.setEnabled(False)
lw=add("list",QListWidget()); lw.addItems(["HHH","HHH"]); lw.setFixedSize(200,60)
te=add("textedit",QTextEdit("HHH")); te.setFixedSize(200,50)
hl=QFrame(); hl.setFrameShape(QFrame.HLine); hl.setFixedWidth(200); add("hline",hl)
sp=QSplitter(Qt.Horizontal); sp.addWidget(QWidget()); sp.addWidget(QWidget()); sp.setFixedSize(100,20); add("splitter",sp)
lab=add("link",QLabel('<a href="x">HHH</a>')); labd=add("link_dis",QLabel('<a href="x">HHH</a>')); labd.setEnabled(False)
w.move(50,50); w.show(); w.activateWindow(); first.setFocus(); wait(700)
out("active",w.isActiveWindow(),"size",w.width(),w.height())
im=w.grab().toImage()
def R(n): x=ws[n]; return QRect(x.mapTo(w,QPoint(0,0)),x.size())
for n in ws:
    q=R(n); my=q.top()+q.height()//2
    out(n,"size",q.width(),q.height(),"hint",ws[n].sizeHint().width(),ws[n].sizeHint().height(),"row mid x0..:",row(im,my,q.left(),q.left()+10),"right:",row(im,my,q.right()-4,q.right()+1))
    mx=q.left()+ (10 if n[:5] in("check","radio") else min(40,q.width()//2+12))
    out("   col at x",mx-q.left(),col(im,mx,q.top(),q.bottom()+1) if q.height()<40 else (col(im,mx,q.top(),q.top()+8),col(im,mx,q.bottom()-4,q.bottom()+1)))
# indicator bbox for check/radio
for n in ("check_off","radio_off","check_on"):
    q=R(n); bg=hx(p.color(QPalette.Active,QPalette.Window)); xs=[];ys=[]
    for y in range(q.top(),q.bottom()+1):
        for x in range(q.left(),q.left()+20):
            if px(im,x,y)!=bg: xs.append(x-q.left()); ys.append(y-q.top())
    ink=min(x-q.left() for x in range(q.left()+20,q.right()+1) for y in range(q.top(),q.bottom()+1) if px(im,x,y)!=bg)
    out(n,"indicator bbox x",min(xs),max(xs),"y",min(ys),max(ys),"label ink starts x",ink)
    out("   corner 5x5",[[px(im,q.left()+2+x,q.top()+min(ys)+y) for x in range(5)] for y in range(5)])
for n in ("combo","edit","button"):
    q=R(n); tx=hx(p.color(QPalette.Active,QPalette.Text)); pts=[(x-q.left(),y-q.top()) for x in range(q.left()+3,q.right()-24 if n=="combo" else q.right()-3) for y in range(q.top()+4,q.bottom()-3) if px(im,x,y)!=px(im,q.left()+4,q.top()+6)]
    out(n,"text any-ink bbox x",min(a for a,_ in pts),max(a for a,_ in pts),"y",min(b for _,b in pts),max(b for _,b in pts))
# slider / progress grooves
for n in ("slider","slider_dis","progress"):
    q=R(n)
    out(n,"groove col at 20",[(y,px(im,q.left()+20,q.top()+y)) for y in range(q.height()) if px(im,q.left()+20,q.top()+y)!=hx(p.color(QPalette.Active,QPalette.Window))])
    out(n,"groove col at 170",[(y,px(im,q.left()+170,q.top()+y)) for y in range(q.height()) if px(im,q.left()+170,q.top()+y)!=hx(p.color(QPalette.Active,QPalette.Window))])
    if n!="progress": out(n,"handle row",row(im,q.top()+q.height()//2,q.left()+86,q.left()+114))
# caret
le.setText(""); le.setFocus(Qt.OtherFocusReason); wait(100)
for k in range(8):
    im2=le.grab().toImage(); cnt={}
    for y in range(8,24):
        for x in range(3,20): 
            v=px(im2,x,y); cnt[v]=cnt.get(v,0)+1
    if len(cnt)>1: break
    wait(150)
out("caret QLineEdit colours",cnt,"row y16",row(im2,16,0,14))
te.setPlainText(""); te.setFocus(Qt.OtherFocusReason); wait(100)
for k in range(8):
    im2=te.grab().toImage(); cnt={}
    for y in range(4,24):
        for x in range(3,20): 
            v=px(im2,x,y); cnt[v]=cnt.get(v,0)+1
    if len(cnt)>1: break
    wait(150)
out("caret QTextEdit colours",cnt)
# tooltip
from PySide6.QtWidgets import QToolTip
QToolTip.showText(QPoint(100,100),"HHHHHH",w); wait(500)
for t in app.topLevelWidgets():
    if t.metaObject().className()=="QTipLabel":
        ti=t.grab().toImage(); out("tooltip size",t.width(),t.height(),"row",row(ti,t.height()//2,0,8),"col at 20",col(ti,20,0,t.height()))
        tx=hx(p.color(QPalette.Active,QPalette.ToolTipText)); pts=[(x,y) for x in range(1,t.width()-1) for y in range(1,t.height()-1) if px(ti,x,y)!=px(ti,2,t.height()//2)]
        out("   ink bbox",min(a for a,_ in pts),max(a for a,_ in pts),min(b for _,b in pts),max(b for _,b in pts))
# tabs
for doc in (False,True):
    tw=QTabWidget(); tw.setDocumentMode(doc); tw.addTab(QWidget(),"One"); tw.addTab(QWidget(),"Two"); tw.addTab(QWidget(),"Three"); 
    if doc: tw.setTabsClosable(True)
    tw.resize(400,150); tw.show(); wait(300); i=tw.grab().toImage(); tb=tw.tabBar(); 
    out("tabwidget doc",doc,"tab0",tb.tabRect(0).getRect(),"tab1",tb.tabRect(1).getRect(),"bar pos",tb.pos().toTuple(),"col tab0 x=12",col(i,tb.x()+12,0,40),"row y=10",row(i,10,0,6))
    out("   tab1 fill",px(i,tb.x()+tb.tabRect(1).x()+6,tb.y()+10),"pane",px(i,200,100),"bar bg right",px(i,390,10))
# main window status bar
mw=QMainWindow(); mw.setCentralWidget(QWidget()); sb=mw.statusBar(); l=QLabel("x"); sb.addWidget(l); mw.resize(300,200); mw.show(); wait(300); i=mw.grab().toImage()
out("statusbar rect",sb.geometry().getRect(),"label",l.geometry().getRect(),"col",col(i,150,sb.y()-1,sb.y()+5),"last",col(i,150,197,200),"left",row(i,sb.y()+8,0,4))
out("PM splitter",st.pixelMetric(QStyle.PM_SplitterWidth),"tooltip frame",st.pixelMetric(QStyle.PM_ToolTipLabelFrameWidth),"SH_DialogButtonLayout",st.styleHint(QStyle.SH_DialogButtonLayout),"SH_ScrollBar_Transient",st.styleHint(QStyle.SH_ScrollBar_Transient))
d=QDialog(); dl=QVBoxLayout(d); bb=QDialogButtonBox(QDialogButtonBox.Ok|QDialogButtonBox.Cancel); dl.addWidget(bb); d.show(); wait(300)
o=bb.button(QDialogButtonBox.Ok).geometry(); ca=bb.button(QDialogButtonBox.Cancel).geometry(); out("dialog bb",bb.geometry().getRect(),"ok",o.getRect(),"cancel",ca.getRect(),"gap",ca.left()-o.right()-1)
```

### `probe2.py` (M2)

```python
import sys
from PySide6.QtCore import Qt, QPoint, QRect, QTimer, QEventLoop
from PySide6.QtGui import QFont,QFontMetricsF,QFontMetrics,QColor,QPalette,QImage,QPainter,QRegion
from PySide6.QtWidgets import *
from PySide6.QtTest import QTest
S=sys.argv[1]; app=QApplication(sys.argv[:1])
def out(*a): print(f"[{S}]",*a,flush=True)
def wait(ms):
    l=QEventLoop(); QTimer.singleShot(ms,l.quit); l.exec()
def hx(c): return c.name() if c.alpha()==255 else c.name(QColor.NameFormat.HexArgb)
def px(im,x,y): return hx(im.pixelColor(x,y))
st=app.style(); out("style",st.metaObject().className())
for pt in (8,10,12,13.5):
    f=QFont("Noto Sans"); f.setPointSizeF(pt); m=QFontMetricsF(f); out("font",pt,"height",m.height(),"lineSpacing",m.lineSpacing(),"int height",QFontMetrics(f).height(),"pixel",QFontMetrics(f).fontDpi(), app.fontMetrics().height())
w=QWidget(); lay=QVBoxLayout(w); le=QLineEdit("x"); lay.addWidget(le)
lw=QListWidget(); lw.addItems(["HHHH"]*4); lay.addWidget(lw)
lf=QListWidget(); lf.addItems(["HHHH"]*4); lf.setFrameShape(QFrame.NoFrame); lay.addWidget(lf)
tw=QTableWidget(4,2); 
for r in range(4):
    for c in range(2): tw.setItem(r,c,QTableWidgetItem("HHHH"))
lay.addWidget(tw)
# a button used as default in this dialog-like window
w.resize(300,600); w.show(); w.activateWindow(); wait(500)
for n,v in (("list framed",lw),("list noframe",lf),("table",tw)):
    v.setFocus(); v.setCurrentIndex(v.model().index(1,0)); wait(400)
    im=v.viewport().grab().toImage(); r=v.visualRect(v.model().index(1,0)); r0=v.visualRect(v.model().index(0,0))
    hi=hx(app.palette().color(QPalette.Active,QPalette.Highlight)); my=r.y()+4
    xs=[x for x in range(im.width()) if px(im,x,my)==hi]; ys=[y for y in range(r.y()-2,r.bottom()+3) if 0<=y<im.height() and px(im,r.x()+100 if n!="table" else r.x()+60,y)==hi]
    tx=[ (x,y) for x in range(r.x()+6,r.x()+80) for y in range(r.y()+4,r.bottom()-3) if px(im,x,y)!=hi]
    out(n,"frameShape",v.frameShape().name,"frameWidth",v.frameWidth(),"row0",r0.getRect(),"row1",r.getRect(),"highlight x",min(xs),max(xs),"y",min(ys) if ys else None,max(ys) if ys else None,"ink x",min(a for a,_ in tx),"ink y",min(b for _,b in tx),max(b for _,b in tx),"viewport w",im.width())
    out("   corner",[[px(im,min(xs)-0+x,(min(ys) if ys else r.y())+y) for x in range(5)] for y in range(4)])
# default button in an inactive window; disabled flat etc
d=QDialog(); dl=QVBoxLayout(d); b=QPushButton("OK"); b.setDefault(True); dl.addWidget(b); e=QLineEdit(); dl.addWidget(e); d.show(); d.activateWindow(); e.setFocus(); wait(600)
im=b.grab().toImage(); out("default active",d.isActiveWindow(),px(im,1,17),px(im,6,17)); w.activateWindow(); wait(800); im=b.grab().toImage(); out("default in inactive window",d.isActiveWindow(),px(im,1,17),px(im,6,17),"shadow row",px(im,20,33))
# main window tools area edges
mw=QMainWindow(); tb=QToolBar(); tb.addAction("A"); mw.addToolBar(tb); mw.setCentralWidget(QWidget()); mw.resize(300,200); mw.show(); mw.activateWindow(); wait(500); im=mw.grab().toImage()
out("tools area col x=150",[px(im,150,y) for y in range(0,tb.geometry().bottom()+5)],"row y=10",[px(im,x,10) for x in range(3)],[px(im,x,10) for x in range(297,300)],"tb",tb.geometry().getRect())
w.activateWindow(); wait(800); im=mw.grab().toImage(); out("tools area inactive",mw.isActiveWindow(),px(im,150,5),"edge",px(im,150,tb.geometry().bottom()))
# group box
```

### `corner.py`

```python
from PySide6.QtGui import *; from PySide6.QtCore import *
app=QGuiApplication([])
def img(f):
    i=QImage(30,30,QImage.Format_ARGB32_Premultiplied); i.fill(QColor("white")); p=QPainter(i); p.setRenderHint(QPainter.Antialiasing); f(p); p.end(); return i
def pen(r):
    def f(p):
        p.setPen(QPen(QColor("black"),1.001)); p.setBrush(QColor("black")); p.drawRoundedRect(QRectF(4,4,20,20).adjusted(.5005,.5005,-.5005,-.5005),r,r)
    return img(f)
def fill(r):
    def f(p): p.setPen(Qt.NoPen); p.setBrush(QColor("black")); p.drawRoundedRect(QRectF(4,4,20,20),r,r)
    return img(f)
def d(a,b): return sum(abs(a.pixelColor(x,y).red()-b.pixelColor(x,y).red()) for x in range(30) for y in range(30))
for c in (4.5,4.0):
    a=pen(c); print("centre-line radius",c,"pen 1.001; summed pixel difference against a filled box of outline radius", {r:d(a,fill(r)) for r in (3.5,4.0,4.5,5.0,5.5)})
```

### `compute.py`

```python
# mix = KColorUtils::mix: linear per sRGB channel (kcolorutils.cpp at kguiaddons v6.31.0); rounded to 8 bits
def h(s): return [int(s[i:i+2],16) for i in (1,3,5)]
def X(v): return '#'+''.join('%02x'%int(x+0.5) for x in v)
def mix(a,b,t): return X([x+(y-x)*t for x,y in zip(h(a),h(b))])
def over(bg,fg,a): return mix(bg,fg,a)
T={'L':dict(Window='#eff0f1',WindowText='#232629',Base='#ffffff',Text='#232629',Button='#fcfcfc',ButtonText='#232629',HL='#3daee9',TT='#f7f7f7',TTx='#232629',Hdr='#dee0e2',dW='#e3e5e7',dWT='#a0a1a3',dB='#f0f0f0',dBT='#a8a9aa',dBase='#f3f3f3'),
   'D':dict(Window='#202326',WindowText='#fcfcfc',Base='#141618',Text='#fcfcfc',Button='#292c30',ButtonText='#fcfcfc',HL='#3daee9',TT='#292c30',TTx='#fcfcfc',Hdr='#292c30',dW='#1f2124',dWT='#686a6c',dB='#272a2e',dBT='#6d6f72',dBase='#131517')}
for s,c in T.items():
    print(s,'separator/frame outline mix(Window,WindowText,.2)',mix(c['Window'],c['WindowText'],.2))
    print(s,'button/combo frame mix(Button,ButtonText,.2)',mix(c['Button'],c['ButtonText'],.2))
    print(s,'tooltip outline mix(ToolTipBase,ToolTipText,.2)',mix(c['TT'],c['TTx'],.2))
    print(s,'expander arrow mix(WindowText,Window,.15)',mix(c['WindowText'],c['Window'],.15))
    print(s,'groove WindowText@.14 over Window',over(c['Window'],c['WindowText'],.14))
    print(s,'slider/progress fill HL@.7 over Window',over(c['Window'],c['HL'],.7))
    print(s,'disabled groove dWT@.14 over dW',over(c['dW'],c['dWT'],.14))
    print(s,'disabled button/combo/slider-thumb outline mix(dB,dBT,.2)',mix(c['dB'],c['dBT'],.2))
    print(s,'disabled input/list/unchecked box outline mix(dW,dWT,.2)',mix(c['dW'],c['dWT'],.2))
    print(s,'window outline active mix(Header bg,Text,.2)',mix(c['Hdr'],c['Text'],.2),'inactive',mix(c['Window'],c['Text'],.2))
    print(s,'frameBackground mix(Window,Base,.3)',mix(c['Window'],c['Base'],.3),'its tab outline',mix(mix(c['Window'],c['Base'],.3),c['WindowText'],.2))
    print(s,'sidebar hover HL@.3 over Base',over(c['Base'],c['HL'],.3),'segment/tab hover @.2 over Window',over(c['Window'],c['HL'],.2))
```
