# windows-11: preset values against their sources (0.8.3 facts, 2026-12-13)

Builder: `native-theme/src/presets/windows.rs`. Readers: `native-theme/src/windows.rs`, `native-theme/src/reader/windows.rs`.

## Sources
- microsoft-ui-xaml tag `winui3/release/2.5.1` (`src/controls/dev/`, `src/dxaml/`). A file named without more is this
  tag's; "Common :n" is `Common_themeresources_any.xaml`. **Against 8463f45:** the 38 control files compared are
  byte-identical but `CommandBarFlyout_themeresources.xaml` (one added setter, used here for nothing); of 13 core files,
  `DXamlCore.cpp`, `TextServicesHost.cpp` and `FontAndScriptServices.h` differ, so their line numbers here are 2.5.1's.
  2.5.1 also carries `*_perf2026.xaml` variants: no resource value read here differs in them.
- Windows Community Toolkit v8.2.251219; windows-dev-docs a3812316d; winapps-winrt-api 554b7e3a.
- `docs/evidence/winui-host/2026-11-06-run-42308526155` ("frames.toml"; WinUI 2.5.1 on Windows 11 25H2, light, 96 DPI).
  Its README names pictures this branch does not hold; they are on the local branch `v0.8.0-tools-hosts-m1b`
  (commit efbffffe7), read with `git show`.
- `docs/evidence/os-probe/2026-10-26-run-40348854007/os-probe-windows-11-arm/probe.toml` ("probe.toml").
- Colours are RRGGBBAA here, ARGB inside a quoted resource. Composites, the text-scale formula and the shadow fit were
  computed by script.

## The font family
1. **What WinUI asks for.** `XamlAutoFontFamily` becomes "Segoe UI Variable" only where the default language is written
   in Latin script alone (`LOCALE_SSCRIPTS` = `Latn;`, PALFontAndScriptServices.cpp:212-218); for any other script
   "Segoe UI"; for ja and ko the `LanguageFontGroup` UI font (:178-199). Learn's page says Greek and Russian get the
   Variable font too (typography.md, "Languages"); the 2.5.1 code does not give it to them.
2. **The name depends on the font API.** "Segoe UI Variable" is the *typographic* family (SegUIVar.ttf). In
   DirectWrite's older weight-stretch-style collection the families are "Segoe UI Variable Text", "... Display" and
   "... Small". Measured on Windows 11: through `IDWriteFactory::GetSystemFontCollection`, the base family
   "Segoe UI Variable" is not found (`Aa -> Segoe UI Regular`, frames.toml, the base family's read), while "Segoe UI Variable Text" is
   (frames.toml, the Text family's read). The README's sentence that both "map nothing to themselves" is wrong for the second.
3. **Our toolkits.** iced and egui choose a face through fontdb, which files the typographic family first (fontdb 0.24.0
   `parse_names`): "Segoe UI Variable" should match. Not verified on the font file. gpui calls
   `IDWriteFontSet::GetMatchingFonts(family, ..)` (gpui-pre-windows 0.3.16 `direct_write.rs`); Microsoft's page does not
   say which family name it compares: **not verified**. If it is the older name, gpui needs "Segoe UI Variable Text".
4. **Windows 10** has no Segoe UI Variable (Learn's Windows 10 font list). WinUI then falls back to the system's
   fallback, Segoe UI (CompositeFontFamily.cpp:685-703; read in the code, not measured). Ours: iced falls to cosmic-text's list, Segoe UI first; gpui to
   its stack, which holds Segoe UI; **egui keeps its own built-in font**, because `substitute_family` returns `None` on
   Windows. `Typography::fallbacks` exists, is empty, and no connector reads it.
5. **So** the family cannot be changed as a constant alone. It needs: the fallback "Segoe UI" that a connector really
   uses; the gpui name settled (one run on the Windows runner listing `GetMatchingFonts` counts for both names); and a
   decision on row V1, since on a live desktop the reader's "Segoe UI" 9 pt replaces the preset's family **and size**.

## (1) Disputed values
"Common :n" etc. as above. The rows marked FIXED ALREADY are at the end.

| # | home (widget.part.property, scheme, state) | builder constant/function | value today | value the source gives | source | verdict | does the system reader replace it on a live desktop? | visible effect of the change |
|---|---|---|---|---|---|---|---|---|
| D1 | typography.body.family and every label made from it (both schemes) | `FONT_FAMILY`, `typography()` | "Segoe UI" | "Segoe UI Variable" where the default language is written in the Latin script alone; "Segoe UI" for other scripts; for ja and ko the family `LanguageFontGroup` recommends. Needs a fallback "Segoe UI" (see "The font family" below: the name differs by toolkit, and Windows 10 has no such font) | TextBlock_themeresources.xaml:11 `Value="XamlAutoFontFamily"`, generic.xaml:3939; resolved in PALFontAndScriptServices.cpp:171-243 (:203 the Variable name, :212-218 the non-Latin exception), FontAndScriptServices.h:29 `L"Segoe UI Variable"`; measured on Windows 11 25H2: frames.toml `button_font_family = "Segoe UI Variable"` (winui-host run 42308526155) | WRONG | yes: `ui_font` = `lfMessageFont` = "Segoe UI" (row V1), so a preset change alone shows only where no reader runs | every text: other letter shapes and widths; on Windows 10 or with the wrong name, a toolkit fallback font |
| D2 | typography.line_height_multiplier, body and monospace line height (both) | `LINE_HEIGHT` | 1.43 | (a) 20/14 = 1.4286, the published Body 14/20 epx; (b) 1.3301, what WinUI draws (18.6211 px at 14 px) | (a) windows-dev-docs a3812316d typography.md:108 "14/20 epx"; (b) TextBlock_themeresources.xaml:16 `LineStackingStrategy MaxHeight` and no LineHeight, textblock_lineheight.md:22 (winapps-winrt-api 554b7e3a) "0 ... determined automatically from the current font"; frames.toml `[[text]]`, 1.330078 at 12, 14, 20, 28 and 68 px alike | CHOICE: (a) is the better one while the four text-scale entries state the same published ramp (widget labels carry no line height). If (b) is chosen, caption, headline, title1 and display must move with it: 15.96, 26.60, 37.24, 90.45 px | the size it multiplies is replaced (V1), the factor is not | none under (a); about 1.4 px less between the lines of running text under (b) |
| D3 | button.body.min_size[0] (both) | `BUTTON_MIN_WIDTH` | 64 | none (0) | measured: frames.toml `button_min_width = 0.0`; Button_themeresources.xaml:153-170 sets none; frameworkelement_minwidth.md:24 "The default is `0`" | WRONG: unstated | no | a button with a short label ("OK") becomes narrower |
| D4 | button.body.min_size[1] (both) | `BUTTON_MIN_HEIGHT` | 32 | no minimum is set (0), but a button at WinUI's font is drawn 32 high | measured: frames.toml `button_min_height = 0.0`, `button_actual_size = { width = 66.0, height = 32.0 }`: 5 + 6 padding + 2 border + a label line of 18.62 laid out as 19 | CHOICE: keep 32, the measured height, cited as such; a pure reading of the style states none | no | none if 32 is kept |
| D5 | button.body, input.field, combo_box.field fill, DISABLED: light | `LIGHT.control_fill_disabled` | #f9f9f9 at alpha 0x00 | #f9f9f9 at alpha 0x4d (`srgb8(0xf9f9_f94d)`) | Common_themeresources_any.xaml:223 `#4DF9F9F9`; Button :131, TextBox :133, ComboBox :245 `ResourceKey="ControlFillColorDisabledBrush"` | WRONG | no (no system colour outside high contrast) | a disabled control gets a faint fill: over the window #f5f5f5 instead of #f3f3f3 |
| D6 | the same, DISABLED: dark | `DARK.control_fill_disabled` | #333333 at alpha 0x00 | #ffffff at alpha 0x0b (`srgb8(0xffff_ff0b)`) | Common_themeresources_any.xaml:19 `#0BFFFFFF`; Button :33, TextBox :26, ComboBox :35 | WRONG | no (no system colour outside high contrast) | over the window #2a2a2a instead of #202020 |
| D7 | checkbox.indicator, radio.indicator fill, DISABLED unchecked (both) | `indicator()`, the same `control_fill_disabled` | alpha 0 | alpha 0: #ffffff00. It needs a field of its own once the row above is corrected | CheckBox_themeresources.xaml:232, :56 `ControlAltFillColorDisabledBrush`; Common_themeresources_any.xaml:237, :33 `#00FFFFFF` | RIGHT | no (no system colour outside high contrast) | none; correcting the shared field without splitting it would wrongly fill the box |
| D8 | list.item_label colour, DISABLED: light | `list()`, `disabled_text` | #0000005c | the rest colour at opacity 0.3: 0xe4 x 0.3 = 68.4, #00000044 | ListViewItem_themeresources.xaml:158 `ListViewItemDisabledThemeOpacity` 0.3, applied by the presenter (:256); no disabled foreground exists | WRONG (the row fades; a text alpha carries the text part of it) | no (no system colour outside high contrast) | disabled rows are paler: #b2b2b2 instead of #9b9b9b on the window |
| D9 | list.item_label colour, DISABLED: dark | the same | #ffffff5d | 255 x 0.3 = 76.5: #ffffff4d (rounded up) | ListViewItem_themeresources.xaml:6 | WRONG | no (no system colour outside high contrast) | #626262 instead of #717171 on the window |
| D10 | list.container stroke (both) | `list()`, `border(roles, ..)` | 1 px of the default border, radius 4 | none | generic.xaml:9284-9318 at 2.5.1: the ListView style sets no BorderBrush, BorderThickness, Background or CornerRadius | WRONG: no stroke, no corners | its width is (`SM_CXBORDER`) | the outline round lists and tables goes |
| D11 | scrollbar.thumb fill: light | `LIGHT.scrollbar_thumb` | #c2c2c2 | #00000072 | ScrollBar_themeresources.xaml:149-150 `ScrollBarThumbBackground` = `ControlStrongFillColorDefaultBrush`; Common_themeresources_any.xaml:226 `#72000000` | WRONG: the "measured" #c2c2c2 has no Windows evidence file in `docs/evidence/`, no mode and no named scroll bar; the preset's track (transparent) and its 6 px thumb are WinUI's already | no | a clearly darker handle: #868686 on the window |
| D12 | scrollbar.thumb fill: dark | `DARK.scrollbar_thumb` (None: the muted text, #ffffffc5) | #ffffffc5 (by fallback) | #ffffff8b | ScrollBar_themeresources.xaml:37-38; Common_themeresources_any.xaml:22 `#8BFFFFFF` | WRONG | no | a dimmer handle: #9a9a9a instead of #cccccc on the window |
| D13 | scrollbar.thumb fill, HOVER (both) | `scrollbar_thumb_hover` | #a0a0a0 | the rest colour: #00000072 / #ffffff8b | ScrollBar_themeresources.xaml:395-423: the thumb templates have the states Normal and Disabled only; :571-572 set the same brush | WRONG | no | the handle no longer changes colour under the pointer (WinUI widens it instead) |
| D14 | scrollbar.min_thumb_length | `SCROLLBAR_MIN_THUMB_LENGTH` | 17 | 30 (24 of it visible: 3 px of transparent stroke at each end) | ScrollBar_themeresources.xaml:181 `ScrollBarVerticalThumbMinHeight` 30, set :705, :185 stroke 6. Win32: `SM_CYVTHUMB` 17 (probe.toml) | CHOICE: 30 (or 24 as drawn), since thumb width, colours and track are WinUI's; 17 is the Win32 bar's | yes: `SM_CYVTHUMB` (V6) | a longer handle in long documents |
| D15 | scrollbar.thumb width | `SCROLLBAR_THUMB_WIDTH` | 6 | 6 under the pointer (12 less 2 x 3), 2 otherwise (8 less 2 x 3) | ScrollBar_themeresources.xaml:180, :182, :185, :395, :484, :587 | RIGHT (the expanded bar; the collapsed 2 is a second state) | no | none |
| D16 | scrollbar.overlay_mode | `SCROLLBAR_OVERLAY` | false | true, the default setting | ScrollBar/ScrollViewer: DXamlCore.cpp:4841-4853 reads `HKCU\Control Panel\Accessibility\DynamicScrollbars`, "Enabled by default"; ScrollView: ScrollViewLightup.cpp:94 `AutoHideScrollBars()`; the bar lies over the content: ScrollViewer_themeresources.xaml:208 `Grid.ColumnSpan="2"`; `AutoHideScrollBars = true` on every Windows probe image | WRONG | not read today; it should be (V8) | scroll bars float and hide instead of taking a 17 px column. The largest layout change here |
| D17 | colors.shadow (both) | `LIGHT.shadow`, `DARK.shadow` | #00000018 (9.4 %), #00000040 (25 %) | light popup: about 13-14 % black, offset about 8 down | measured here from `motion-flyout_shadow_white.png` (branch `v0.8.0-tools-hosts-m1b`, commit efbffffe7): a one-Gaussian fit gives alpha 0.131, sigma 4.9, offset 8.4, residual 1.7 of 255, so the geometry is not exactly Gaussian. Fluent's low ramp gives 14 % (platform-facts §2.1.3; the Fluent page was not read again) | CHOICE: light #00000024 (14 %), which agrees with the measurement; today's 0x18 reads as a hex/percent slip. Dark: not measured, 14 % or 20 % by the same page; run the host's flyout pass in dark | no | slightly stronger shadows in light, weaker in dark |
| D18 | list.row fill, alternate (both) | `list_alternate_row` | #f9f9f9 / #262626 | none | ListViewItem_themeresources.xaml has no alternating resource and generic.xaml:9284-9330 no alternating row; the Learn list page has no word of it | NO SOURCE: leave the rule out, a row then keeps the list's fill | no | striped tables lose their stripes |
| D19 | colors.selection.foreground, text_selection.foreground: dark | `DARK.selection_foreground` | #ffffff | #ffffff | TextServicesHost.cpp:573-574 at 2.5.1: `case COLOR_HIGHLIGHTTEXT: return RGB(0xFF, 0xFF, 0xFF);` outside high contrast, in both themes; beside it `TextOnAccentFillColorSelectedText` #FFFFFF, Common_themeresources_any.xaml:11, :215 | RIGHT: no probe is needed any more | no | none |
| D20 | menu.panel fill: light | `LIGHT.menu_background` | #f9f9f9 | #f9f9f9 | measured: the open MenuFlyout is #f9f9f9 over a white and over a black window (`motion-flyout_shadow_white.png`, `_black.png`, efbffffe7): the drawn, opaque colour; AcrylicBrush_themeresources.xaml:96 `FallbackColor="#F9F9F9"` is the same | RIGHT | no (no system colour outside high contrast) | none |
| D21 | menu.panel fill: dark | `DARK.menu_background` | #2c2c2c | not published | the backdrop states no colour (AcrylicBrush_themeresources.xaml:54 `<DesktopAcrylicBackdrop .../>`); the same-named brush falls back to #2C2C2C | NO SOURCE: keep #2c2c2c (light's brush fallback was proved equal to what is drawn); settle it with the host's `flyout_shadow` pass under the dark theme | no (no system colour outside high contrast) | none |
| D22 | input.field outline, FOCUSED (both) | `input()`, `outside_stroke(.., accent_fill)` | the accent on four sides, 1 px | the accent on the bottom edge alone, 2 px; the other three sides #0000000f / #ffffff12, 1 px | TextBox_themeresources.xaml:136, :29, :164-173, :57-66; Common_themeresources.xaml:25, :11 `TextControlBorderThemeThicknessFocused` 1,1,1,2, set TextBox :303 | WRONG | the accent is (`AccentDark1` / `AccentLight2`) | a focused field shows Windows 11's underline instead of a coloured frame |
| D23 | splitter.handle, HOVER and PRESSED (both) | `splitter()` | the rest line's colour | WinUI 3: none. Windows Community Toolkit `SizerBase` (GridSplitter): hover #0000000f / #ffffff0b, pressed #00000018 / #ffffff12 | SplitView_themeresources.xaml has no PointerOver key; SizerBase.xaml:10, :12, :22, :24 at v8.2.251219 `ControlAltFillColorTertiaryBrush`, `...QuarternaryBrush` | CHOICE: the Toolkit's, as the preset already takes its segmented control from there; see row U28 for the width | no (no system colour outside high contrast) | the splitter reacts to the pointer |
| D24 | progress_bar.track.min_size[0] | `PROGRESS_BAR_MIN_WIDTH` | 100 | none (0) | ProgressBar.xaml:3-12 sets MinHeight only; frameworkelement_minwidth.md:24 | NO SOURCE: unstated is correct | no | a progress bar may be narrower than 100 |
| D25 | layout.widget_gap | `WIDGET_GAP` | 6 | 8 | windows-dev-docs a3812316d hub/apps/design/basics/content-basics.md:26 "**8epx** between buttons", :44 "**8epx** between control and header" (:53 gives 12 between a control and its label) | WRONG | no | 2 px more between controls |
| D26 | layout.container_margin | `CONTAINER_MARGIN` | 6 | 16 | content-basics.md:71 "**16epx** between surface and edge text" (its picture's alt text says 12) | WRONG | no | 10 px more inside panels and groups |
| D27 | layout.window_margin | `WINDOW_MARGIN` | 10 | 24; 12 in a window up to 640 px wide | hub/apps/develop/ui/controls/navigationview.md:257 "We recommend 12px margins for your content area when NavigationView is in `Minimal` mode and 24px margins otherwise" | WRONG: 24, the usual window's | no | 14 px more at the window's edges |
| D28 | layout.section_gap | `SECTION_GAP` | 18 | 12 | content-basics.md:62 "**12epx** between content areas" | WRONG | no | sections 6 px closer |
| D29 | icons.sizes.dialog, .panel (2 keys) | `ICON_DIALOG`, `ICON_PANEL` | 22, 20 | none | no WinUI resource or Win32 metric of that meaning (generic.xaml and the control files read) | NO SOURCE: unstated is correct | no | the toolkit's own size |
| D30 | dialog.icon size | `DIALOG_ICON_SIZE` | 32 | none: a ContentDialog has no icon | ContentDialog_themeresources.xaml:220-262 has title, content and buttons only. (A Win32 message box's icon was not looked up.) | NO SOURCE: unstated is correct | no | none in most applications |
| D31 | segmented_control.segment.min_size[1] | `SEGMENT_HEIGHT` | 28 | 30 | SegmentedItem.xaml:638-639 at v8.2.251219: the icon 16 wide and high in a 0,7,0,7 margin = 30; the label 5 + 19 + 6 = 30 too (19 = the measured 14 px label line, laid out) | WRONG | no | 2 px taller, the height of the other controls with the group's border |
| D32 | menu.item corners (both) | `menu()`: unstated | unstated | 4 | MenuFlyout_themeresources.xaml:309 `ControlCornerRadius`; the panel :285 `OverlayCornerRadius` 8 | WRONG (the facts cell says "rectangular") | no | a rounded menu highlight |
| D33 | high contrast: hovered row of list, menu and navigation; switch off; slider; scroll bar; tab; expander | `list()`, `menu()`, `sidebar()`, `switch()`, `slider()`, `scrollbar()`, `tab()`, `expander()` | the normal light or dark colours stay | the table "High contrast" below gives each | the `HighContrast` dictionaries of each control's file, resolved by script through Common_themeresources_any.xaml and generic.xaml | WRONG | the eight system colours are read; the builder does not use them here | under a contrast theme: visible hover, a legible off switch and slider |
| D34 | high contrast: link label, HOVER and PRESSED | `link()`, `lay_accent_over()` | the preset's accent shades | hovered `COLOR_WINDOWTEXT`, pressed `COLOR_HIGHLIGHT` | Hyperlink_themeresources.xaml:11-12 to generic.xaml:2097, :2073 | WRONG | as above | a link stays legible under the pointer |
| D35 | high contrast: input.field outline, DISABLED | `input()`: not stated | the rest outline (button text) | `COLOR_GRAYTEXT` | generic.xaml:2659 `TextControlBorderBrushDisabled` = `SystemControlDisabledBaseLowBrush`, :2025 `SystemColorGrayTextColor`; disabled text also grey (:2651, :2028) | WRONG (the backlog says the spike table has no colour; generic.xaml does) | as above | a disabled field looks disabled |
| D36 | high contrast: input.field fill | `input()`, `hc.button_face` | `COLOR_BTNFACE` | `COLOR_BTNFACE` | generic.xaml:2652 `TextControlBackground` = `SystemControlBackgroundAltMediumLowBrush`, :2008 `SystemColorButtonFaceColor` | RIGHT: the builder is right, the facts cell's `COLOR_WINDOW` is Win32's edit control | yes | none |
| D37 | input.caret timeout | `caret.blink_timeout_ms` | unstated | a rule: the whole blink periods that fit in 5 s, at least 3: floor(5000 / 1060) x 1060 = 4240 ms at the default 530 | TextBoxView.cpp:2742-2763; TextSelectionSettings.cpp:39 5.0; TextBoxHelpers.cpp:55-89 (period = 2 x blink time). WinUI does not read `SPI_GETCARETTIMEOUT` here | CHOICE: 4240 beside the preset's 530, and the rule in the reader (V9) | no | the caret stops blinking after about 4 s |
| D38 | checkbox.indicator corners | `corners(layout.corner_radius)` | 4 | 4 | CheckBox_themeresources.xaml:294 `ControlCornerRadius` | RIGHT | no | none |
| D39 | tooltip delay | `TOOLTIP_SHOW_MS` | 800 | 2 x `SPI_GETMOUSEHOVERTIME` = 800 | ToolTipService_Partial.cpp:1731-1783; hover time 400 on the probe images | RIGHT | no (V10) | none |
| D40 | card.container shadow | `card()`: `Shadows(None)` | none | (a) none: WinUI has no card control and the Toolkit's `SettingsCard` draws a border only; (b) elevation 8 | (a) SettingsCard.xaml:98-134; (b) layering.md:67 "**Card** Elevation value: 8 Stroke width: 1" | CHOICE: (a); no implementation draws (b), and shadows.md:37-50 does not list a card among the controls that cast one | no | none |
| D41 | input.field outline, HOVER: dark | `elevation_stroke` | #ffffff12, edge #ffffff8b | the same | TextBox_themeresources.xaml:28, :48-56 | FIXED ALREADY | no (no system colour outside high contrast) | - |
| D42 | checkbox and radio indicator, HOVER (both) | `checkbox_hover` | #0000000f / #ffffff0b | the same | CheckBox_themeresources.xaml:230, :54; Common :235, :31 | FIXED ALREADY | no (no system colour outside high contrast) | - |
| D43 | segmented_control.segment, HOVER (both) | `subtle_fill` | #00000009 / #ffffff0f | the same | SegmentedItem.xaml:128-129, :11-12 | FIXED ALREADY | no (no system colour outside high contrast) | - |
| D44 | toolbar.bar outline | `TOOLBAR_BORDER_WIDTH` | 0 | 0 | CommandBar_themeresources.xaml:795, :842 | FIXED ALREADY | no | - |
| D45 | popover.panel outline: dark | `DARK.flyout_stroke` | #00000033 | the same | FlyoutPresenter_themeresources.xaml:6; Common :51 | FIXED ALREADY | no (no system colour outside high contrast) | - |
| D46 | progress_bar padding; sidebar padding across | `PROGRESS_BAR_PADDING_*`, `SIDEBAR_PADDING_HORIZONTAL` | 0; 3 | 0; 3 | ProgressBar.xaml:155; NavigationView_themeresources.xaml:228, :233 | FIXED ALREADY | no | - |
| D47 | tab.label colour; tab.tab fill, SELECTED (both) | `tab()` | `TextFillColorSecondary`; #f9f9f9 / #282828 | the same | TabView_themeresources.xaml:12, :90, :7, :85 | FIXED ALREADY | no (no system colour outside high contrast) | - |
| D48 | card.container fill (both) | `card()`, `view_background` | #ffffffb3 / #ffffff0d | the same | Common :260, :56; SettingsCard.xaml:11, :40-41 | FIXED ALREADY | no (no system colour outside high contrast) | - |
| D49 | the window's border and disabled text: dark (old #454545) | `window_border`, `disabled_text` | #00000019, #ffffff5d | the same | Common :46, :8 | FIXED ALREADY | no (no system colour outside high contrast) | - |
| D50 | toolbar.button_label, CHECKED; the elevation borders' edges; combo_box arrow column | `toolbar()`, `elevation_stroke()`, `COMBO_BOX_ARROW_AREA_WIDTH` | stated | the same | AppBarToggleButton_themeresources.xaml:22, :152; Common :186-206, :382-405; ComboBox_themeresources.xaml:567 | FIXED ALREADY | no (no system colour outside high contrast) | - |

### High contrast: what each unmapped brush becomes (row "high contrast: hovered row ...")
Resolved by script from each file's `HighContrast` dictionary. "Today" is what the builder leaves there.

| part, state | source gives | source line | today |
|---|---|---|---|
| list highlight HOVER, PRESSED | `COLOR_HIGHLIGHT`, text `COLOR_HIGHLIGHTTEXT` | ListViewItem :83-84, :89-90 | the subtle fills, the window's text |
| list text at rest | `COLOR_BTNTEXT` | ListViewItem :88 | `COLOR_WINDOWTEXT` |
| menu item HOVER, PRESSED | `COLOR_HIGHLIGHT`, text `COLOR_HIGHLIGHTTEXT` | MenuFlyout :90-91, :95-96 | the subtle fill, the preset's text |
| menu separator, panel outline | `COLOR_WINDOWTEXT` | MenuFlyout :88, :124 | separator right, outline unstated |
| sidebar item HOVER, PRESSED, SELECTED | `COLOR_HIGHLIGHT`, text `COLOR_HIGHLIGHTTEXT` | NavigationView :142-143, :149, :154-155, :161 | the subtle fills, the preset's text |
| switch track off: rest, HOVER and PRESSED, DISABLED | `COLOR_BTNFACE`, `COLOR_HIGHLIGHTTEXT`, `COLOR_WINDOW` | ToggleSwitch :75-78 | light or dark values |
| switch outline off: rest, HOVER and PRESSED, DISABLED | `COLOR_BTNTEXT`, `COLOR_HIGHLIGHT`, `COLOR_GRAYTEXT` | ToggleSwitch :79-82 | light or dark values |
| switch thumb off: the same states | `COLOR_BTNTEXT`, `COLOR_HIGHLIGHT`, `COLOR_GRAYTEXT` | ToggleSwitch :83-86 | light or dark values |
| switch on: outline 1 px | rest `COLOR_HIGHLIGHT`, HOVER and PRESSED `COLOR_BTNTEXT`, DISABLED `COLOR_GRAYTEXT` | ToggleSwitch :65, :91-94 | none |
| switch on: fill PRESSED, DISABLED | `COLOR_BTNFACE`, `COLOR_WINDOW` | ToggleSwitch :89-90 | the accent, the disabled accent |
| switch thumb on: rest, HOVER and PRESSED, DISABLED | `COLOR_HIGHLIGHTTEXT`, `COLOR_BTNTEXT`, `COLOR_GRAYTEXT` | ToggleSwitch :95-98 | the preset's on-accent colour |
| slider track, DISABLED | `COLOR_BTNTEXT`, `COLOR_GRAYTEXT` (2 px high, :81) | Slider :67, :70 | light or dark values |
| slider filled part DISABLED | `COLOR_GRAYTEXT` (rest `COLOR_HIGHLIGHT`, right) | Slider :74 | the disabled accent |
| slider handle | `COLOR_BTNTEXT` | Slider :66 | #ffffff / #454545 |
| scroll bar thumb: rest, DISABLED | `COLOR_BTNTEXT`, `COLOR_GRAYTEXT` | ScrollBar :94-95 (:82-85 for the unused keys) | light or dark values |
| tab: rest, HOVER and PRESSED, SELECTED | fill `COLOR_BTNFACE`, `COLOR_HIGHLIGHT`, `COLOR_WINDOW`; text `COLOR_WINDOWTEXT`, `COLOR_HIGHLIGHTTEXT`, `COLOR_HIGHLIGHT` | TabView :162-171 | window fill, the preset's fills and texts |
| expander header; HOVER and PRESSED | fill `COLOR_BTNFACE`, text and 2 px outline `COLOR_BTNTEXT`; text and outline `COLOR_HIGHLIGHT` | Expander :53-59, :62 | `COLOR_WINDOW`, the window's text and border |
| combo box HOVER fill | `COLOR_WINDOW` (rest and PRESSED `COLOR_BTNFACE`) | ComboBox :137-139 | light or dark values |
| toolbar button HOVER, PRESSED | `COLOR_HIGHLIGHT` | AppBarButton :41-42 | right already |

## (2) The other `(uncited)` values
The builder has 114 `(uncited)` keys. 14 of them are backlog items and stand in (1); the 100 others are here, grouped.

| # | home (widget.part.property, scheme, state) | builder constant/function | value today | value the source gives | source | verdict | does the system reader replace it on a live desktop? | visible effect of the change |
|---|---|---|---|---|---|---|---|---|
| U1 | list.item_label colour, SELECTED (both) | `list()` | the window's text | `TextFillColorPrimary`: #000000e4 / #ffffff | ListViewItem_themeresources.xaml:178, :26 | RIGHT | no (no system colour outside high contrast) | none |
| U2 | segmented_control.segment_label, SELECTED (both) | `segmented_control()` | the window's text | the same | SegmentedItem.xaml:154-155, :36-37 (Toolkit v8.2.251219) | RIGHT | no (no system colour outside high contrast) | none |
| U3 | sidebar.item_label, SELECTED (both) | `sidebar()` | the window's text | the same | NavigationView_themeresources.xaml:95, :29 | RIGHT | no (no system colour outside high contrast) | none |
| U4 | menu.item_label, DISABLED (both) | `menu()` | #0000005c / #ffffff5d | the same | MenuFlyout_themeresources.xaml:180, :14 | RIGHT | no (no system colour outside high contrast) | none |
| U5 | link.label, PRESSED (both) | `link_pressed` | #0067c0 / #4cc2ff | the same: `AccentTextFillColorTertiary` = Dark1 / Light2 | Hyperlink_themeresources.xaml:17, :7; Common_themeresources_any.xaml:299, :95; probe.toml `AccentDark1`, `AccentLight2` | RIGHT | yes, from the accent shades | none |
| U6 | slider.thumb fill (both) | `slider_thumb` | #ffffff / #454545 | the same: `ControlSolidFillColorDefault` | Slider_themeresources.xaml:123, :19; Common :228, :24 | RIGHT | no (no system colour outside high contrast) | none |
| U7 | popover.text colour: dark | `popover()` | #ffffff | the same | FlyoutPresenter_themeresources.xaml:21-39 sets no Foreground; text takes `DefaultTextForegroundThemeBrush` = `TextFillColorPrimaryBrush`, Common_themeresources.xaml:14, :42 | RIGHT | no (no system colour outside high contrast) | none |
| U8 | link.container fill (both) | `LINK_BACKGROUND` | transparent | transparent: an inline Hyperlink is text; HyperlinkButton `SubtleFillColorTransparentBrush` | HyperlinkButton_themeresources.xaml:9, :24 | RIGHT | no | none |
| U9 | typography.monospace family, size (2 keys), weight | `MONO_FAMILY`, `MONO_SIZE_PT`, `MONO_WEIGHT` | "Cascadia Mono", 10.5 pt, 400 | none: Windows has no monospace setting and WinUI no monospace style | Cascadia Mono is in Learn's Windows 11 font list, not found in its Windows 10 list; typography.md names Consolas the fixed-width font; Windows Terminal's own default is Cascadia Mono, 12 pt (profile-appearance.md:67, :79) | NO SOURCE. Family: keep, with Consolas as fallback for Windows 10. Size: the body's, so no number of its own | no | none on Windows 11 |
| U10 | layout.border_width | `BORDER_WIDTH` | 1 | 1 | Button_themeresources.xaml:127, :29 `ButtonBorderThemeThickness` 1; `SM_CXBORDER` 1 (probe.toml) | RIGHT | yes, `SM_CXBORDER` | none |
| U11 | layout.shadow_enabled | `SHADOW_ENABLED` | true | true for menus, flyouts, dialogs, tooltips; not for push buttons or lists (row X9) | shadows.md:35-50 (windows-dev-docs a3812316d); measured under the MenuFlyout | RIGHT | no | none |
| U12 | icons.theme | `ICON_THEME` | "segoe-fluent" | none: Windows has no icon themes | generic.xaml:20 names a symbol font only, which `ICON_SET` carries | NO SOURCE: this project's own name for the set, not a platform value; harmless | no | none |
| U13 | icons.sizes.small | `ICON_SMALL` | 16 | 16 | probe.toml `[windows.system_metrics.SM_CXSMICON] ForDpi_96 = 16` | RIGHT | yes | none |
| U14 | icons.sizes.large | `ICON_LARGE` | 32 | 32 | probe.toml `[...SM_CXICON] ForDpi_96 = 32` | RIGHT | yes | none |
| U15 | button.icon_text_gap | `BUTTON_ICON_TEXT_GAP` | 8 | 8 (WinUI's Button has no icon slot; this is its labelled app-bar button and its drop-down button) | AppBarButton_themeresources.xaml:116 `AppBarButtonTextLabelOnRightMargin` 8,16,12,10; DropDownButton.xaml:93 `Margin="8,0,0,0"` | RIGHT | no | none |
| U16 | checkbox and radio indicator size | `CHECKBOX_INDICATOR_SIZE` | 20 | 20 | CheckBox_themeresources.xaml:270 | RIGHT | no | none |
| U17 | checkbox and radio label_gap | `CHECKBOX_LABEL_GAP` | 8 | 8 | CheckBox_themeresources.xaml:274 `CheckBoxPadding` 8,5,0,0 | RIGHT | no | none |
| U18 | list.row min height, padding top, bottom, right | `LIST_ROW_*` | 40; 0, 0, 12 | the same | ListViewItem_themeresources.xaml:166, :14, :241 `16,0,12,0`, :245 | RIGHT | no | none |
| U19 | scrollbar.track thickness | `SCROLLBAR_GROOVE_WIDTH` | 17 | 12 (WinUI `ScrollBarSize`); 17 (Win32 `SM_CXVSCROLL`) | ScrollBar_themeresources.xaml:180; probe.toml `SM_CXVSCROLL` | CHOICE: 12, with the WinUI thumb it already holds | yes, 17 (V5) | a narrower bar |
| U20 | tooltip.panel padding top, bottom, max width | `TOOLTIP_*` | 6, 8, 320 | the same | ToolTip_themeresources.xaml:76 `9,6,9,8`, :77 | RIGHT | no | none |
| U21 | input.field min height, padding top, bottom, left | `INPUT_*` | 32; 5, 6, 10 | the same | generic.xaml:4021, :96; Common_themeresources.xaml:26, :12 `10,5,6,6` (generic.xaml:4100's 10,3,6,6 is overridden by it) | RIGHT | no | none |
| U22 | text_area.field padding top, bottom, left | `TEXT_AREA_*` | 5, 6, 10 | the same | the same TextBox | RIGHT | no | none |
| U23 | slider.track thickness | `SLIDER_TRACK_HEIGHT` | 4 | 4 | Slider_themeresources.xaml:110, :6 | RIGHT | no | none |
| U24 | slider.thumb diameter | `SLIDER_THUMB_DIAMETER` | 18 | 22 as drawn: the 18 layout box with a border drawn 2 outside it on each side | Slider_themeresources.xaml:169-170, :198 `<Border Margin="-2" Background="{ThemeResource SliderOuterThumbBackground}"` | WRONG (the accent dot inside it, 12 x 0.86 = 10.3 at rest, has no field: row X10) | no | a larger handle |
| U25 | slider.tick_mark_length | `SLIDER_TICK_LENGTH` | 4 | 4 | Slider_themeresources.xaml:109, :5 | RIGHT | no | none |
| U26 | progress_bar.track thickness | `PROGRESS_BAR_TRACK_HEIGHT` | 1 | 1 (the filled part is 3: row X8) | ProgressBar_themeresources.xaml:30 | RIGHT | no | none |
| U27 | progress_bar.track padding top, bottom | `PROGRESS_BAR_PADDING_VERTICAL` | 0 | 0 | ProgressBar.xaml:3-12, :155 (Control.Padding's default) | RIGHT | no | none |
| U28 | splitter.divider_width | `SPLITTER_DIVIDER_WIDTH` | 1 | 1 (SplitView's pane edge); 8 wide with a 4 x 24 grip (Toolkit `SizerBase`) | SplitView_themeresources.xaml:7, :29; SizerBase.xaml:45-47, :66-67 at v8.2.251219 | CHOICE: 1 as the drawn line; the Toolkit's 8 is the area that takes the pointer | no | none |
| U29 | spinner.diameter | `SPINNER_DIAMETER` | 32 | 32 | ProgressRing.xaml:12-13 | RIGHT | no | none |
| U30 | spinner.min_diameter | `SPINNER_MIN_DIAMETER` | 16 | 16 | ProgressRing.xaml:9-10 | RIGHT | no | none |
| U31 | spinner.stroke_width | `SPINNER_STROKE_WIDTH` | 4 | 3 at 32 px: 1.5 x 5 x 32 / 80 | ProgressRingIndeterminate.cpp:211-215 (scale 5, `StrokeThickness(1.5F)`), :385 size 80 x 80; `ProgressRingStrokeThickness` 4 is in no template or code file of the control (ProgressRing.xaml, .cpp and both visuals read) | WRONG | no | a thinner ring |
| U32 | menu.icon_text_gap, item padding top, bottom | `MENU_ICON_TEXT_GAP`, `MENU_ITEM_PADDING_*` | 12; 4, 5 | 28 - 16 = 12; 4, 5 (mouse, pen, keyboard) | MenuFlyout_themeresources.xaml:212, :388, :261, :363-370 | RIGHT | no | none |
| U33 | tab.tab min height, corners, padding top, bottom | `TAB_*` | 32, 8, 3, 3 | the same (8 on the top corners) | TabView_themeresources.xaml:242, :254; TabView.xaml:297, :562 | RIGHT | no | none |
| U34 | tab.tab shadow | `tab()` | none | none | TabView.xaml and TabView.cpp draw none (shadows.md:49 lists TabView among shadow casters, without saying which part) | RIGHT | no | none |
| U35 | toolbar.bar corners, padding top, bottom, left | `TOOLBAR_*` | 0; 0, 0, 4 | the same | CommandBar_themeresources.xaml:795 (no corners closed), :80 `4,0,0,0` | RIGHT | no | none |
| U36 | popover.panel padding top, bottom | `POPOVER_*` | 15, 17 | the same | FlyoutPresenter_themeresources.xaml:20 `16,15,16,17` | RIGHT | no | none |
| U37 | switch.track width, height, radius; thumb diameter | `SWITCH_*` | 40, 20, 10; 12 | the same (14 hovered) | ToggleSwitch_themeresources.xaml:507-508, :510, :515 | RIGHT | no | none |
| U38 | dialog.panel size limits, button_gap | `DIALOG_*` | 320, 548, 184, 756; 8 | the same | ContentDialog_themeresources.xaml:46-50, :12-16 | RIGHT | no | none |
| U39 | dialog.title size (2 keys), weight | `DIALOG_TITLE_*` | 15 pt (20 px), 600 | the same | ContentDialog_themeresources.xaml:238 `FontSize="20" ... FontWeight="SemiBold"` | RIGHT | no (the family is) | none |
| U40 | dialog.panel padding top, bottom | `DIALOG_PADDING_*` | 24, 24 | the same | ContentDialog_themeresources.xaml:52, :18 | RIGHT | no | none |
| U41 | combo_box.field min height, min width, arrow size, arrow column, padding top, right, bottom | `COMBO_BOX_*` | 32, 64, 12, 38; 5, 0, 7 | the same | ComboBox_themeresources.xaml:327, :582; :321, :571; :582; :567; :341 `12,5,0,7` | RIGHT | no | none |
| U42 | segmented_control.segment padding top, bottom | `SEGMENT_PADDING_*` | 5, 6 | the same | SegmentedItem.xaml:649 `0,5,0,6` | RIGHT | no | none |
| U43 | card.container corners | `CARD_CORNER_RADIUS` | 8 | 4 | SettingsCard.xaml:124 (Toolkit v8.2.251219) `ControlCornerRadius`; geometry.md:32-33: 8px for "Top-level containers such as app windows, flyouts and dialogs", 4px for "In-page elements" | WRONG: no source gives a card 8 | no | less rounded cards |
| U44 | card.container padding top, bottom (and left, right, cited to the facts as a "convention") | `CARD_PADDING_VERTICAL`, `CARD_PADDING_HORIZONTAL` | 12 | 16 on all four sides | SettingsCard.xaml:99 `16,16,16,16`; content-basics.md:71 "**16epx** between surface and edge text" | WRONG | no | 4 px more inside a card |
| U45 | expander header height, arrow size, arrow gap, content indent, frame, padding top, bottom, left | `EXPANDER_*` | 48, 12, 30, 16, true; 0, 0, 16 | the same (30 = 20 + (32 - 12) / 2) | Expander_themeresources.xaml:77, :85, :81, :84, :86, :38, :80 | RIGHT | no | none |
| U46 | card.container shadow | `card()` | none | none drawn; Learn's elevation value 8 | see the disputed list's card row | CHOICE: none | no | none |

## Reader values
| # | home (widget.part.property, scheme, state) | builder constant/function | value today | value the source gives | source | verdict | does the system reader replace it on a live desktop? | visible effect of the change |
|---|---|---|---|---|---|---|---|---|
| V1 | typography.body family, size, weight | `overrides_from_settings` `ui_font` = `lfMessageFont` | Segoe UI, 9 pt (12 px), 400 | WinUI reads none of it: `XamlAutoFontFamily`, 14 px. Win32 dialogs do use it | PALFontAndScriptServices.cpp:171-243; generic.xaml:3961 `ControlContentThemeFontSize` 14; probe.toml `lfMessageFont` | CHOICE: the preset is WinUI 3's in every other value, so 14 px and its family are the better ones; the reader should then give the family only for a language WinUI does not draw in Segoe UI Variable. A decision for the rationale: it changes every text | this is the reader | on every live Windows desktop all text grows from 12 to 14 px and changes face. Larger than any preset correction |
| V2 | window.title font | `title_bar_font` = `lfCaptionFont` | Segoe UI, 12 px, 400 | Segoe UI Variable, 12 px, 400 | TitleBar.xaml:238; TextBlock_themeresources.xaml:19-22 | CHOICE: size and weight agree; the family as V1 | - | the face only |
| V3 | menu.item_label font | `menu_font` = `lfMenuFont` | Segoe UI, 12 px | Segoe UI Variable, 14 px | MenuFlyout_themeresources.xaml:304 `ControlContentThemeFontSize` | CHOICE: as V1 | - | larger menu text |
| V4 | tooltip.text, status_bar.text font | `status_bar_font` = `lfStatusFont` | Segoe UI, 12 px | tooltip: Segoe UI Variable, 12 px; WinUI has no status bar | ToolTip_themeresources.xaml:29, :51-52 | CHOICE: size right; the family as V1 | - | the face only |
| V5 | scrollbar.track thickness | `scrollbar_width_px` = `SM_CXVSCROLL` | 17 | 12 for a WinUI bar, which reads no metric | ScrollBar_themeresources.xaml:180; `SM_CXVSCROLL` not in ScrollBar_Partial.cpp | CHOICE: not laid over, if the preset takes 12 | - | see the preset row |
| V6 | scrollbar.min_thumb_length | `scrollbar_min_thumb_length_px` = `SM_CYVTHUMB` | 17 | 30 for a WinUI bar. `SM_CYVTHUMB` is the Win32 thumb box's height | ScrollBar_themeresources.xaml:181 | CHOICE: as V5 | - | see the preset row |
| V7 | layout.border_width; icons small, large; the accent and its six shades | `SM_CXBORDER`, `SM_CXSMICON`, `SM_CXICON`, `UISettings.GetColorValue` | 1; 16, 32; as read | the same | probe.toml; SystemThemingInterop.cpp:262-295 | RIGHT | - | none |
| V8 | scrollbar.overlay_mode | not read | - | `UISettings.AutoHideScrollBars`, the same setting as `DynamicScrollbars` | ScrollViewLightup.cpp:92-99; DXamlCore.cpp:4841-4853; winrt-api uisettings_autohidescrollbars.md "Settings -> Ease of Access -> Display -> Automatically hide scroll bars in Windows" | WRONG: missing; a safe WinRT call beside the ones the reader makes | - | the user's setting is followed |
| V9 | caret blink on, off, timeout | `GetCaretBlinkTime` | on = off = the time; no timeout; a failed read keeps the preset | on and off right. WinUI also: 0 gives 500, above 10000 is capped, `SM_CARETBLINKINGENABLED` off means no blink; timeout by the 5 s rule | TextBoxHelpers.cpp:55-89; TextBoxView.cpp:2742-2763 | CHOICE: today's reads are right, the timeout can be derived without a new call | - | the caret stops blinking |
| V10 | tooltip delay | not read | the preset's 800 | 2 x `SPI_GETMOUSEHOVERTIME` | ToolTipService_Partial.cpp:1742-1783 | RIGHT at the default setting; reading it is new `unsafe` | - | none by default |
| V11 | text scale | `with_text_scale(TextScaleFactor)`; the builder multiplies every size by it | linear: 14 px at 150 % is 21 | size + max(18 - e ln(size), 0) x (factor - 1): 19.41 | TextFormatting.cpp:181-203; measured at 150 %: a 14 px line is 25.82 high = 19.41 x 1.3301, a 68 px line 94.79 = 71.27 x 1.3301 (text-scale/frames.toml, branch `v0.8.0-tools-hosts-m1b`) | WRONG (the specification chose linear; WinUI is not) | - | with enlarged text, headings grow far less: 68 px to 71, not 102 |
| V12 | scheme | `is_dark_mode`: BT.601 luma of the foreground above 128 | light for #000000, dark for #ffffff | ((5 G) + (2 R) + B) > (8 x 128) | windows-dev-docs a3812316d apply-windows-themes.md:75-77 | RIGHT for every foreground Windows gives; Microsoft's own formula is the one to cite | - | none |
| V13 | window title bar with "Show accent colour on title bars" | not read | the Mica fallback | not found: no source read here names the drawn colour | probe.toml `ColorPrevalence = 0`, `AccentColor`, `DwmGetColorizationColor` | NO SOURCE: needs a probe run with the setting on | - | - |

## Beyond the brief's two lists
Found while reading the same files. Not in the backlog entries named by the brief, except where the facts pass them on.

| # | home (widget.part.property, scheme, state) | builder constant/function | value today | value the source gives | source | verdict | does the system reader replace it on a live desktop? | visible effect of the change |
|---|---|---|---|---|---|---|---|---|
| X1 | dialog.panel outline (both) | `dialog()`, `border(roles, ..)` | #0000000f / #00000019 | #75757566 in both | ContentDialog_themeresources.xaml:43, :9 `SurfaceStrokeColorDefaultBrush`; Common :254, :50 `#66757575` | WRONG | no (no system colour outside high contrast) | a visible dialog edge: #c1c1c1 / #424242 over the window's colour instead of #e5e5e5 / #1d1d1d |
| X2 | dialog.panel fill (both) | `dialog()`, `window_background` | #f3f3f3 / #202020 | the button row: the same; the title and content area: #ffffff / #ffffff0d over it, #2b2b2b | ContentDialog_themeresources.xaml:233 `ContentDialogTopOverlay`, :42, :8 = `LayerFillColorAltBrush`; Common :265, :61 | CHOICE: the model has one panel fill; the larger area is #ffffff / #2b2b2b | no (no system colour outside high contrast) | a white dialog in light |
| X3 | tooltip.panel outline: dark | `tooltip()`, `border(roles, ..)` | #00000019 | #00000033 | ToolTip_themeresources.xaml:9 `SurfaceStrokeColorFlyoutBrush`; Common :51 (light :33, :255 #0000000f, equal to today's) | WRONG | no (no system colour outside high contrast) | a slightly stronger edge |
| X4 | menu.separator and separator colour: dark | `menu()`, `separator()` | #00000019 | #ffffff15 | MenuFlyout_themeresources.xaml:5, AppBarSeparator_themeresources.xaml:5 `DividerStrokeColorDefaultBrush`; Common :53 `#15FFFFFF` (light :257 #0000000f, equal to today's) | WRONG | no (no system colour outside high contrast) | separators become visible in dark: light lines (#323232 on the window) instead of near-black ones on near-black |
| X5 | menu.panel outline, corners, padding; item height, PRESSED fill (both) | `menu()`: unstated | unstated | outline 1 px #0000000f / #00000033; corners 8; padding 0,2; each item in a 4,2,4,2 margin, 28 high at WinUI's font; pressed #00000006 / #ffffff0a | MenuFlyout_themeresources.xaml:203, :41, :208, :285, :255, :259, :174, :8; height measured: three items in 102 px, (102 - 2 - 4) / 3 - 4 = 28 (frames.toml `child_screen_rect`) | WRONG (unstated where a source exists) | no (no system colour outside high contrast) | menus look like Windows 11's |
| X6 | sidebar.container outline (both) | `sidebar()`, `border(roles, ..)` | 1 px of the default border | none on a docked pane | NavigationView.xaml:127 `RootSplitView.BorderBrush` `Transparent` in `PaneNotOverlaying`, the state whose background the preset states; the line beside it belongs to the content area (:392, NavigationView_themeresources.xaml:115, :234) | WRONG | its width is | no line round the side panel |
| X7 | tab.label size; window.title size (no reader) | `tab()`, `window()`: the body's | 14 px | 12 px | TabView_themeresources.xaml:245 `TabViewItemHeaderFontSize` 12, TabView.xaml:575; TitleBar.xaml:238 `CaptionTextBlockStyle` | WRONG | the body font is (12 px); the title font is (`lfCaptionFont`, 12 px: equal) | smaller tab titles and window title |
| X8 | progress_bar.progress thickness and corners; track corners | `progress_bar()` | the fill takes the 1 px track's thickness; corners 1.5 on the track | fill 3 high with corners 1.5; track 1 high with corners 0.5 | ProgressBar_themeresources.xaml:29-32; ProgressBar.xaml:157-164 | WRONG | no | a progress bar three times as thick where it is filled |
| X9 | button.body and list.container shadow | `button()`, `list()`: shadows unstated, which means the connector's shadow | on | none | Button_themeresources.xaml:172, generic.xaml:9318: no Shadow; shadows.md:37-50 names neither | WRONG: `Shadows(None)` | no | buttons and lists cast no shadow where a connector draws one |
| X10 | slider: the accent dot in the handle | no field | absent | 10.3 px at rest, 14 hovered, 8.5 pressed, in the accent's fill | Slider_themeresources.xaml:199, :166, :173 and the scales 0.86, 1.167, 0.71 of its states | WRONG as a model gap | the accent is | the handle's most visible part is missing |
| X11 | primary button: HOVER, PRESSED, DISABLED fill; DISABLED label (both) | `button()`: `primary(..)` keeps the rest fill; disabled takes the neutral one | #0067c0 / #4cc2ff; disabled `control_fill_disabled`, label `disabled_text` | hover the accent fill at 0.9, pressed at 0.8; disabled #00000037 / #ffffff28, label #ffffff / #ffffff87 | Button_themeresources.xaml:104-106, :6-8, :110, :12; Common :330-331, :242, :38, :218, :14 | WRONG | the accent is | the accent button reacts to the pointer; disabled it is grey, not empty |
| X12 | input.field fill, HOVER and FOCUSED (both) | `input()`: unstated | the rest fill | hover #f9f9f980 / #ffffff15; focused #ffffff / #1e1e1eb3 | TextBox_themeresources.xaml:131-132, :24-25; Common :220, :16, :225, :21 | WRONG (unstated where a source exists) | no (no system colour outside high contrast) | a focused field turns white (light) or darker (dark) |

## Counts
- (1) disputed, 50 rows: WRONG 21, RIGHT 7, NO SOURCE 5, CHOICE 7, FIXED ALREADY 10
- (2) uncited, 100 keys in 46 rows: WRONG 5, RIGHT 87, NO SOURCE 5, CHOICE 3
- reader values, 13 rows: WRONG 2, RIGHT 3, NO SOURCE 1, CHOICE 7
- beyond the lists, 12 rows: WRONG 11, CHOICE 1

## Wrong cells of `docs/platform-facts.md` (Windows column)
| section, row | says | the source says |
|---|---|---|
| §1.2.4 Button min height; §2.3 `min_height` | "~27px", "27 (derived: 14 text + 5+6 pad + 2 border)" | 32, measured: the label's line is 18.62 (laid out 19), not 14 |
| §1.2.4 Menu item height; §2.6 `row_height` | "~23px" and "~31px"; ❓ "a font-metric value no source states" | 28 measured with mouse padding, 4 + 5 + 19, in a 32 pitch; with touch padding the same sum is 36 |
| §2.6 `border.corner_radius` | "(none) — items are rectangular" | 4, `ControlCornerRadius`, MenuFlyout_themeresources.xaml:309 |
| §2.6 `separator_color`; §2.18 `line_color` | ← `defaults.border.color` | `DividerStrokeColorDefault` #0F000000 / #15FFFFFF: another colour in dark |
| §2.6 `background_color` | the drawn colour not published ❓ | light: #f9f9f9, measured; dark still open |
| §2.6 `panel_padding_*`, `active_background`, `active_text_color`, `min_row_height` | ❓ not collected | padding 0,2 (:255); pressed `SubtleFillColorTertiary` and `TextFillColorPrimary` (:174, :179); no minimum |
| §2.22 `border.color` | ← `defaults.border.color` | `SurfaceStrokeColorDefault` #66757575 in both modes |
| §2.12 `border.color`, `border.line_width` | ← the defaults | none on a docked pane (NavigationView.xaml:127) |
| §2.3 `border.shadow_enabled` | ← the default, "yes" | none: the template has no shadow |
| §2.8 `thumb_color`, `thumb_hover_color` | "#c2c2c2", "#a0a0a0" (measured) | no evidence file; WinUI #72000000 / #8BFFFFFF at rest and hovered |
| §2.8 `overlay_mode` | "Which scroll bars follow it ❓" | WinUI's ScrollView (`AutoHideScrollBars`) and ScrollBar/ScrollViewer (`DynamicScrollbars`, default on). Win32 bars: not read |
| §2.8 `groove_width`, `min_thumb_length`, `thumb_width` | the Win32 metrics only | WinUI: 12; 30; 6 expanded, 2 collapsed |
| §1.2.4 ProgressRing stroke; §2.23 `stroke_width` | 4 | 3 at 32 px: the resource of that name is used by nothing |
| §1.2.4 Slider thumb; §2.9 thumb | 18 | 18 is the layout size; 22 is drawn |
| §2.20 all four rows | "(none)" | 8, 16, 24 (12 narrow), 12: Learn's *Content layout and spacing* and *NavigationView* |
| §2.26 `border.corner_radius`, `border.padding_*` | 8px (OverlayCornerRadius); 12px (convention) | 4 and 16: the Toolkit's `SettingsCard`, Learn's Geometry and Content layout |
| §2.17 | "no draggable divider control" | true of WinUI; the Toolkit, already the source of §2.25, has one (`GridSplitter`) |
| §2.4 `caret_blink_timeout` | "how WinUI's rule relates to it was not read" | `CheckCaretBlinkTimeout` uses a constant 5 s, not the system's time-out |
| §2.1.3 `selection_text_color` | "WinUI 3 states no selected-text foreground" | TextServicesHost.cpp:573-574: white outside high contrast |
| §2.11 | no tab font size; inherits 14 | `TabViewItemHeaderFontSize` 12 |

## What could not be verified
- Which family name gpui's `GetMatchingFonts` wants, and the family names recorded inside SegUIVar.ttf (no copy here):
  one listing run on a Windows runner.
- Whether the variable font's optical size follows the text size in iced, egui and gpui. WinUI does it by itself.
- Dark mode: no Windows evidence was taken in it. Needed: the menu's backdrop colour and the flyout's shadow
  (`flyout_shadow` pass with the dark theme). Every other dark value above is from a resource file.
- The shadow's real geometry (window, dialog, tooltip): one flyout in light was fitted, not exactly Gaussian.
- The title bar's colour and text with "Show accent colour on title bars" on.
- Values marked "computed" from the template (22 px slider handle, 3 px ring, 30 px segment, 2 and 6 px scroll thumb)
  were not measured on screen.
- The Fluent 2 elevation page (14 % / 20 %) was not read again.
- Win32's own scroll bars and which of them hide.

## Measured in December 2026

Errors of the 0.8.3 preset that no row above holds. The column *source* names the row of [measured/windows-rows.md](measured/windows-rows.md).
What the same measurements correct in the rows above stands in [measured/windows.md](measured/windows.md), its rows R, which beat them.

| # | home | today | measured | source | verdict | unit |
|---|---|---|---|---|---|---|
| E1 | `radio.dot` size | 12 in every state | 12 at rest, 14 hovered, 10 pressed, 14 disabled; pressed while unchecked shows a 10 px dot, #ffffff \| #000000. The dot also has an elevation outline by source | W-50, W-9 | WRONG | W1 |
| E2 | `switch.thumb`, DISABLED | no rule: off keeps #0000009e \| #ffffffc5 (#5c5c5c \| #cccccc, computed), on dark keeps #000000 | off #9b9b9b \| #717171, which is #5C000000 \| #5DFFFFFF (computed); on dark #a7a7a7, which is #87FFFFFF over the disabled track (computed); on light #ffffff is right | W-90 | WRONG | W1 |
| E3 | `scrollbar.track` fill | transparent | #f9f9f9 \| #2c2c2c expanded | W-55 | WRONG | W1 |
| E4 | `combo_box.field` and `button.body` fill, HOVER and PRESSED | opaque #f6f6f6, #f5f5f5 \| #323232, #272727 | the same over the window, but the brush is translucent: the pressed combo field over white / black is #fdfdfd / #4b4b4b \| #ffffff / #080808. Right only on the plain window. The button shares the constant; it was not drawn over another ground | W-58, W-91 | WRONG | W1 |
| E5 | `tab.tab` SELECTED stroke | 1 px on four sides | 1,1,1,0: open at the bottom, and 1 px outside the box. U33 covers the corners only | W-89 | WRONG | W1, K1 |
| E6 | `slider` focus ring | none stated | round the whole control: 7 px out at the sides, 0 above and below; 2 px outside, 1 px inside; by keyboard only. Section 2.1 gives a container to check box and radio only. Backlog 558 has no unit | W-51, W-92 | WRONG | A1, K3 |
| E7 | `toolbar.button_label` size | the body's (12 today by the reader, 14 after V1) | 12 px with the label below the icon | W-40 | WRONG | W1 |
| E8 | `window.title` colour | inactive #00000072 \| #ffffff87 (#868686 \| #969696, computed); active light #000000e4 | the bar the system draws: inactive #919191 \| #797979; active light #000000, dark #ffffff. The preset copies WinUI's own TitleBar control, by its comment | W-86, W-97 | WRONG | W1; choose one of the two |
| E9 | shadows and the menu's outline under high contrast | shadow colours stay | no popup has a shadow; the menu's border is 2 px | W-57, W-45 | WRONG | W2 |
| E10 | `list.highlight` SELECTED with HOVER | #00000009 \| #ffffff0f, as selected | `SubtleFillColorTertiary` (#00000006 \| #ffffff0a) | W-24 (by source, not drawn) | WRONG | W1 |
| E11 | `menu_bar` | the bar's fill only | bar 40 high; items 32 high, 4 from the edge, 8 apart, padded 10,4, corners about 4. Hovered #eaeaea \| #2d2d2d, pressed and open #ededed \| #292929 (open under the pointer looks hovered), pressed label Secondary. High contrast: a label colour, no fill | W-6, W-48, W-76, W-80 | UNSTATED | W1 |
| E12 | `calendar` | unstated | day 40 x 40, margin 1; today in the accent; selected an accent outline; title 14 semibold; the rest in the row | W-27 (by source) | UNSTATED | W1 |
| E13 | `list.highlight` shape; an indicator | no corners, no inset; no part for the indicator | corners about 4, inset 4 at the sides, 2 above and below. Indicator 3 x 16 at its start, accent; disabled #b8b8b8 \| #4e4e4e | W-24, W-65, W-90 | UNSTATED | W1; the indicator A1 |
| E14 | `sidebar.item`, `section_header` | fills only | rows 40 apart, box 36 high inset 4 / 2, indicator 3 x 16, icon 16 at 16, label at 48; group header 14 semibold Secondary | W-23, W-66 | UNSTATED | W1 |
| E15 | combo list's selected mark; the list's place | no part; none | pill 3 x 16, item corners 3. The open list covers the field, the selected row over it | W-11 (by source), W-58 | UNSTATED | W1, K1 |
| E16 | `segmented_control.segment` SELECTED outline and corners; hover layer | fill only; hover fills the whole segment | outline #dfdfdf, lower edge #c0c0c0 (dark lower edge #3f3f3f), corners about 4; hover layer 55 x 24 at 2,4 in a 59 x 32 item | W-14, W-53 | UNSTATED | W1, K1 |
| E17 | `switch.thumb` PRESSED | no rule | 17 x 14. Section 1 names only the 14 under the pointer (U37) | W-54 | UNSTATED | W1 |
| E18 | `dialog.exit_transition` | `None` | grows to 1.05 and fades, gone in 111 to 159 ms; at once with animations off from the start | W-59, W-81 | UNSTATED | W1, K5 |
| E19 | `colors.scrim` | `None` | #4D000000 in both schemes | W-39, W-59 | UNSTATED | W1 |
| E20 | `timings.scrollbar_auto_hide_ms`; the bar's expand and collapse waits | `None` | hides 2.0 s after the last indicator entry, fade 110 to 136 ms; expands about 0.43 to 0.54 s after the pointer is on it, collapses 0.5 s after it leaves; the bar of a programmatic scroll stays 0.52 s | W-99, W-55 | UNSTATED | W1, K5 |
| E21 | `timings.spin_repeat_delay_ms`, `_interval_ms` | `None` | 500, 33 | W-35 | UNSTATED | W1 |
| E22 | submenu waits in the reader | not read | equal to MenuShowDelay: 415 to 435 ms at 400, 139 ms at 100 in a new process; a running WinUI program does not follow a change (W-47). Section 2.2 asks for the time, section 4's reader table lacks the setting. No safe call was looked up here; the registry value holds it | W-5, W-47, W-85 | UNSTATED | W3 |
| E23 | `typography.fallbacks` | none | Yu Gothic UI, Microsoft YaHei UI, Microsoft JhengHei UI, Malgun Gothic and the others, by script | W-42, W-61 | UNSTATED | W3 |
| E24 | `typography.mnemonic_underline`; a key tip | `None`; no part | no underline ever; on Alt a key tip, #767676 with white 12 px text, padding 4. The limits entry of 2026-12-23 has no unit | W-62, W-84 | UNSTATED | W1; the tip A1 |
| E25 | `tab.close_button`, `close_icon` | unstated | 32 x 24, glyph 12, margin 4 before; hovered Subtle Secondary, pressed Tertiary | W-13 (by source) | UNSTATED | W1 |
| E26 | the expander's arrow button; the content's fill | no part; none | 32 x 32, #09000000, #06000000 \| #0FFFFFFF, #0AFFFFFF hovered, pressed. Content fill Secondary, padding 16. Backlog 1216 has no unit | W-22, W-69 | UNSTATED | A1, W1 |
| E27 | the text box's clear button | no part | 30 wide, glyph 12 | W-32 (by source) | UNSTATED | A1 or a stated limit |
| E28 | `toolbar.button` size and corners | unstated | 68 x 64 with the label below, 48 high with it at the right; corners 4 | W-40 | UNSTATED | W1 |
| E29 | corners of `slider.track` and `scrollbar.thumb` | unstated | 2 and 3 | W-10, W-15 (both by source) | UNSTATED | W1 |
| E30 | `dialog.button_row_shares` | `None` | not equal: 85, 89, 80 wide, 8 apart | W-39 | UNSTATED | W1 |
| E31 | disabled empty check box and radio button (D7) | a constant shared with other parts | no fill, a constant of its own | W-49 | WRONG | W1 |
| E32 | `scrollbar.thumb` width (D15) | 6 | 2, and 6 only with the pointer on the bar | W-55 | WRONG | W1 |
| E33 | `tab.tab` corners (U33) | 8 on all four | 8 on the top corners, flares of 4 at the bottom | W-89 | WRONG | W1 |
| E34 | `switch.thumb` HOVER (U37) | 12 | 14 | W-28 | WRONG | W1 |
