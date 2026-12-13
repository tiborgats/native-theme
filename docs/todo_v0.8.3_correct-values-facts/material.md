# material-3: which preset values are wrong (0.8.3 facts)

Builder: `native-theme/src/presets/material.rs` (its submodules are `snapshots.rs` and `tests.rs` only). It has **no system
reader** (module documentation, "The preset has no reader"; nothing under `native-theme/src` reads a Material system), so the
column "reader" is **no** in every row: each change is seen on every desktop that uses the preset.

## Sources and their short names

| short | what | pin |
|---|---|---|
| `v0:` | material-web `tokens/versions/v0_192/`, the token set material-web's components use | v2.5.0 = b4de401e |
| `lat:` | material-web `tokens/versions/latest/sass/`, token set 34.0.21 | v2.5.0 |
| `mw:` | material-web's component styles and `tokens/*.scss` | v2.5.0 |
| `C:` | `compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/`, `libraryversions.toml:29` "1.5.0-beta02" | androidx e4d933c9 |
| `AOSP:` | frameworks/base `data/fonts/fonts.xml` | android-17.0.0_r1 |
| `mdc:` | material-components-android | 1.14.0, 66c334b7 |

- **material-web 2.5.0 and cbd34a89 are one version for this preset.** `diff -rq` of every `tokens/**/*.scss` and every
  `*/internal/*.scss` of the two commits prints nothing. The two token sets that really differ are `v0` and `lat`, both present in
  both commits; Compose's generated `*Tokens.kt` are the third.
- **Compose Material 3 1.5.0 is stable since 2026-11-18** (release notes "Version 1.5.0 / Nov 18 2026"; Google Maven lists
  `1.5.0`; `libraryversions.toml` at its commit 919e948e says "1.5.0"). Compared with e4d933c9: the whole `tokens/` folder is
  identical, and so are the values cited below from `MaterialTheme.kt`, `Checkbox.kt` and `Slider.kt` (the other files cited are
  byte-identical). So every `C:` row holds for the stable release; only `MaterialTheme.kt`'s line numbers move there
  (text selection `:276`, `:282`).
- **Which version the builder follows: `v0`**, with material-web's implementation for what has no token. Where material-web states
  nothing the builder already takes Compose (tooltip delay, padding and width, caret blink, tab minimum width, drawer padding) and
  mdc (dialog entrance, disabled label). Rule used for the verdicts, so that the preset ends on one version: **`v0`/`mw` first;
  Compose only where material-web states nothing; a Compose value that differs from a stated `v0` value waits for M2d.**
  It takes `lat` in four places: the menu's fonts and states (equal to `v0`, see C4), the selected tonal button (`v0` has no toggle),
  the text button's disabled container (C5) and the drag handle's pressed colour (`v0` has no drag handle).
- Colour constants: a script resolved every `LIGHT`/`DARK` field through `v0:_md-sys-color.scss` and `v0:_md-ref-palette.scss`. All
  19 role fields match in both schemes; `button_hover`, `button_pressed` and `button_checked_hover` recompute exactly. Not a role and
  in no palette: `link_pressed` (both), `link_disabled` light #c4c7c5, the warning and success colours.

## (1) Disputed values

| # | home | builder constant/function | today | source gives | source (quote) | verdict | reader | visible effect |
|---|---|---|---|---|---|---|---|---|
| 1 | `typography.body` size, line height; both schemes | `FONT_SIZE_PX`, `LINE_HEIGHT` | 14 px, 1.43 | `v0` and Compose have the same type scale: body-large 16 / 24, body-medium 14 / 20. material-web names no default text style (only classes). Compose: **16 px, line height 24 / 16 = 1.5** | `C:MaterialTheme.kt:113` "ProvideTextStyle(value = typography.bodyLarge, content = content)"; `C:tokens/TypeScaleTokens.kt:30-31` 16.sp, `:27-28` 24.sp; `mw:typography/_typescale.scss:53-65` (classes only); `v0:_md-sys-typescale.scss:38-39`, `:55-56` | `CHOICE` | no | Better: **16 / 1.5**, the only stated default; 14 has no source as a default. Only with the sizes of "Body size" below, else buttons, tabs, menus and the drawer grow wrongly. App text and list rows grow by 2 px. |
| 2 | `typography.monospace` size | `MONO_SIZE_PX` | 14 px | No Material monospace style. A Compose `Text` with another family keeps the ambient style: 16 px | as row 1 | `CHOICE` | no | Better: the body size, whichever row 1 takes. Code text. |
| 3 | `typography.monospace` family | `MONO_FAMILY` | "Roboto Mono" | Neither token set nor Compose's theme names a monospace face. Android's generic `monospace` is DroidSansMono.ttf; `fonts.xml` has no Roboto Mono | `v0:_md-ref-typeface.scss` (only `brand`, `plain` = Roboto); `AOSP:253-254` "<family name="monospace"> … DroidSansMono.ttf" | `NO SOURCE` | no | Required field, so it cannot be left unstated. The one platform value is Android's generic `monospace`. Not verified: whether the three toolkits resolve the name "monospace" on each OS; test before changing. Seen only where one of the faces is installed. |
| 4 | `button.body.min_size[0]` | `BUTTON_MIN_WIDTH` | 64 | `mw` 64; Compose 58 dp | `mw:button/internal/_shared.scss:91-94` "Buttons have a default min-width of 64px"; `C:Button.kt:1053` "MinWidth: Dp = 58.dp" | `CHOICE` | no | Better: **keep 64**, the builder's version states it. No change. |
| 5 | `button.body.padding` top, bottom | `BUTTON_PADDING_VERTICAL` | 10 | `mw` (40 - max(20, 18)) / 2 = 10; Compose 8 dp inside the same minimum height 40, so one line also sits 10 from the edge | `mw:button/internal/_shared.scss:31-32`; `C:Button.kt:915` "ButtonVerticalPadding = 8.dp", `:1059-1064` | `CHOICE` | no | Better: **keep 10**. The versions differ only where the label is taller than 24 px. |
| 6 | `colors.info` | `roles`, `primary` / `on_primary` | #6750a4 on #ffffff; dark #d0bcff on #381e72 | No info role in `v0`, `lat` or Compose | `v0:_md-sys-color.scss:24-135`, `lat:_md-sys-color.scss`, `C:ColorScheme.kt` (no such role) | `NO SOURCE` | no | Required, cannot be unstated. `primary` is a real role used as a stand-in; no better one exists. Keep and say so. Its origin `Harmonized` is untrue: nothing is harmonized. |
| 7 | `colors.warning` | `warning`, `on_warning` | #7d5700 on #ffffff; dark #e6c18e on #3e2e00 | No role. Material's rule for an app's own colour gives tones 40 / 100 light, 80 / 20 dark of a seed **the app supplies** | material-color-utilities e7dd2e6b `typescript/utils/theme_utils.ts:120-146` "color: tones.tone(40), onColor: tones.tone(100)" / "tone(80)", "tone(20)" | `NO SOURCE` | no | Tones fit (measured L* 39.9 / 100, 80.1 / 20.0), hue and chroma do not come from one palette (HCT 80.1/38.7, 76.1/23.8, 88.8/26.2), so no seed reproduces them by that rule. Required: keep, or derive with the rule from a seed the maintainer names. A measurement cannot settle it. |
| 8 | `colors.success` | `success`, `on_success` | #386a20 on #ffffff; dark #b1d18a on #1b3700 | as warning | as warning | `NO SOURCE` | no | Tones fit (40.0 / 100, 80.1 / 19.9); HCT 138.4/47.7, 132.2/36.1, 134.0/38.0. As warning. |
| 9 | `colors.window.border` and every outline `border()` draws | `roles`, `c.outline` | outline #79747e / #938f99 | Same roles and hex in both versions. `outline`: text field, select, segmented button, `v0`'s outlined button. `outline-variant` #cac4d0 / #49454f: divider, outlined card, data table, Compose's outlined button | `lat:_md-sys-color.scss:116-119` "Outline-variant is used to define the border of a component where 3:1 contrast ratio isn’t required, a container, or a divider."; `v0:_md-comp-outlined-text-field.scss:145`, `_md-comp-outlined-card.scss:58`, `_md-comp-data-table.scss:66`, `_md-comp-divider.scss:25`; `C:tokens/OutlinedButtonTokens.kt:58-59` | `CHOICE` | no | Better: **`outline-variant`**: the role is a window's and a container's border. `input`, `text_area`, `combo_box` and the segmented control's track, segments and separator must then state `outline` themselves, and the splitter too (row 24). Frames and panel edges become much lighter: contrast on the surface 1.62 (dark 1.99) instead of 4.33 (5.87). |
| 10 | `list.container` stroke, corners, shadows | `list`, `border(roles, layout.border_width)`, `corners(layout.corner_radius)` | 1 px outline, radius 12, shadow on (unstated) | List: **no stroke, radius 0, no shadow**. Table: **1 px `outline-variant`, radius 4**. Same in `v0` and Compose for the list | `v0:_md-comp-list.scss:40-42` elevation level0, shape corner-none, no outline token; `mw:list/internal/_list.scss` draws no border; `v0:_md-comp-data-table.scss:34` corner-extra-small, `:66-67` outline-color outline-variant, outline-width 1px | `WRONG` | no | The boxed frame round every list goes. platform-facts §2.15 is right for the list; today's 12 px outline frame is neither reading. The connectors query the container at `NONE`; a `ListVariant::Table` rule shows only where a connector asks for it. |
| 11 | `colors.text_selection` background, foreground | `roles`, `text_selection` | secondary-container #e8def8 / #4a4458, text on-secondary-container | Background **`primary` at 0.4: #6750a466 / #d0bcff66**; no selected-text colour, so the text keeps **on-surface #1d1b20 / #e6e0e9**. `v0`/`lat`: none | `C:MaterialTheme.kt:281` "backgroundColor = primaryColor.copy(alpha = TextSelectionBackgroundOpacity)", `:287` "= 0.4f" | `WRONG` | no | Selected text in fields turns from a pale lilac to a clear violet tint. |
| 12 | `scrollbar.thumb` fill at rest | `scrollbar`, `foreground_muted` | on-surface-variant #49454f / #cac4d0 | **`outline` at 0.7**: #79747e / #938f99 at alpha 0.7 (over the surface #a19ba5 / #6d6a72) | `C:Scrollbar.kt:122` "ThumbOpacity: Float = 0.7f", `:131-132` "outline.copy(alpha = ThumbOpacity)"; material-web has no scroll bar | `WRONG` | no | Handle much lighter. |
| 13 | `scrollbar.track` fill | `scrollbar` | surface, opaque | **transparent** | `C:Scrollbar.kt:89` "trackColor: Color = Color.Transparent" | `WRONG` | no | With overlay mode, no strip over the content. |
| 14 | `scrollbar.track` thickness | `SCROLLBAR_GROOVE_WIDTH` | 12 | **4** (thickness 4 + cross-axis inset 0) | `C:Scrollbar.kt:135` "Thickness: Dp = 4.dp", `:147` "CrossAxisTrackInset: Dp = 0.dp" | `WRONG` | no | Bar 4 px wide. Compose's bar is visual only ("cannot be interacted with", `:49`): on a desktop the pointer target becomes 4 px; weigh it in the rationale. |
| 15 | `scrollbar.min_thumb_length` | `SCROLLBAR_MIN_THUMB_LENGTH` | 30 | **24** | `C:Scrollbar.kt:138` "ThumbMinLength: Dp = 24.dp" | `WRONG` | no | Long pages only. |
| 16 | `scrollbar.thumb` thickness | `SCROLLBAR_THUMB_WIDTH` | 4 | 4 | `C:Scrollbar.kt:135` | `RIGHT` | no | none |
| 17 | `scrollbar.overlay_mode` | `SCROLLBAR_OVERLAY` | false | **true**: drawn over the content's end edge, fades out after 400 ms over 250 ms | `C:Scrollbar.kt:55-56` "shown when scrolling is active and fades out", `:94` "isFadeEnabled: Boolean = true", `:125`, `:128` | `WRONG` | no | The bar takes no width and hides. `timings.scrollbar_auto_hide_ms` (unstated) has the source 400. |
| 18 | `scrollbar.thumb` fill, HOVER | `scrollbar`, `c.outline` | outline | nothing: the thumb has one colour and takes no pointer | `C:Scrollbar.kt:49-50`, `:131-132` | `NO SOURCE` | no | Leaving it unstated is correct (the rest colour then holds). |
| 19 | `scrollbar.thumb` fill, PRESSED | `scrollbar_thumb_pressed` | #625b71 (secondary40) / #aea9b4 (neutral-variant70) | as above; the two tones are not one role | as above | `NO SOURCE` | no | Unstated is correct. |
| 20 | `colors.link`, `link.label` | `roles`, `c.primary` | primary | `primary` | `C:Text.kt:689-692` "SpanStyle(color = primaryColor, textDecoration = TextDecoration.Underline)"; `v0`: no link | `RIGHT` | no | none |
| 21 | `link.label` decoration | `LINK_DECORATION` | None | **Underline** | `C:Text.kt:692`, as above | `WRONG` | no | Links are underlined. |
| 22 | `link.label` colour, HOVER | `link`, `roles.link` | primary | `primary`: the only style given is `style`; no hovered style | `C:Text.kt:691-693`; `androidx ui-text TextLinkStyles.kt` "style … is always applied" | `RIGHT` | no | none |
| 23 | `link.label` colour, PRESSED | `link_pressed` | #4f3d8a / #e8deff | **`primary`**: no pressed style (primary30 is #4f378b, primary90 #eaddff, so neither is a tone) | as above | `WRONG` | no | A pressed link keeps its colour. |
| 24 | `splitter.handle` fill, HOVER | `splitter`, accent fill | primary #6750a4 / #d0bcff | `v0`: no splitter. `lat`: the handle stays **`outline`** under a layer of inverse-on-surface at 0.08: **#837e88 / #8b8791**; Compose the same with its ripple | `lat:_md-comp-drag-handle.scss:36`, `:44`, `:46`; `C:DragHandle.kt:118-122`, `:125` | `WRONG` | no | The hovered divider no longer turns violet. Rest colour: `outline` (`lat:…:36`), to be stated once row 9 changes. |
| 25 | `link.label` colour, DISABLED | `link_disabled` | #c4c7c5 / #49454f | no disabled link in Compose or material-web; #c4c7c5 is in no palette | `C:Text.kt:672-695` | `NO SOURCE` | no | Unstate it, or use `disabled_content` (on-surface at 0.38) as every other disabled label. |
| 26 | `link.container` fill, HOVER | `link_hover_layer` | primary at alpha 0x18 (0.094) | **none**: the link is clickable without any indication | `androidx foundation TextLinkScope.kt:239-240` "indication = null" | `WRONG` | no | No tint behind a hovered link. (0.094 is no Material opacity.) |
| 27 | `link.container` fill | `TRANSPARENT` | transparent | no background in the link's style | `C:Text.kt:692` | `RIGHT` | no | none |
| 28 | `list.item_label` colour, DISABLED | `list`, `disabled_text` | on-surface at 0.38: #1d1b2061 / #e6e0e961 | List: **on-surface at 0.3** (#1d1b204d / #e6e0e94d). 0.38 in `lat`, Compose and `v0`'s data table | `v0:_md-comp-list.scss:45-46` "0.3"; `lat:_md-comp-list.scss:46` 0.38; `C:tokens/ListTokens.kt:66` 0.38f; `v0:_md-comp-data-table.scss:71-72` 0.38 | `WRONG` | no | Barely visible. The builder's citation "0.38 (_md-comp-list.scss:43-45)" misreads the file. It returns to 0.38 with M2d, so it may as well be left with a corrected citation. |
| 29 | `expander.header` fill, HOVER (and PRESSED) | `hover_layer` | on-surface at 0.08 | no expander in `v0`, `mw` or Compose; a full-width list row: on-surface at 0.08 | `v0:_md-comp-list.scss:85-88`; `lat:_md-comp-list-expand.scss` is drawn by no component | `NO SOURCE` | no | Keep under the row rule the builder documents; it now uses the right on-surface (the old #1c1b1f is gone). |
| 30 | `expander.arrow` colour | `c.on_surface_variant` | on-surface-variant | no expander; a row's trailing icon: on-surface-variant | `v0:_md-comp-list.scss:222-223` | `NO SOURCE` | no | Keep, same rule. |
| 31 | `progress_bar.track` padding | `progress_bar` | unstated | **0** on every side | `mw:progress/internal/_linear-progress.scss:60-64`, `:90-92` "inset: 0" | `WRONG` | no | State 0. Seen only where a toolkit has a padding of its own. |
| 32 | `sidebar.container` padding | `SIDEBAR_PADDING_HORIZONTAL` | 12 across | 12; vertical is the app's | `C:NavigationDrawer.kt`, `ItemPadding` (cited in the builder) | `FIXED ALREADY` | no | none |
| 33 | `checkbox` outline, HOVER | `indicator` | on-surface unchecked, none checked | the same | `v0:_md-comp-checkbox.scss:111-112`, `:74` | `FIXED ALREADY` | no | none (the entry "hover outlines the presets do not state yet" still calls it unset) |
| 34 | radio's size and shape | `radio`, `RADIO_INDICATOR_SIZE`, `RADIO_DOT_SIZE` | 20, a ring and a 10 dot in primary | the same | `v0:_md-comp-radio-button.scss:34`, `:45`; `mw:radio/internal/radio.ts:119` | `FIXED ALREADY` | no | none (the entry "Radio: Material's radio is not the checkbox's shape" is answered) |
| 35 | `disabled_opacity` beside disabled colours | `DISABLED_OPACITY` | 1.0 | 1.0, dims by colour | `v0:_md-comp-filled-button.scss:42-46` | `FIXED ALREADY` | no | none |
| 36 | `combo_box` outline, open or focused | `combo_box` (no rule) | unstated | **2 px `primary`**; an open select is drawn focused | `v0:_md-comp-outlined-select.scss:156-157`; `mw:select/internal/select.ts:409` "focused=${this.focused \|\| this.open}" | `WRONG` | no | An open or focused drop-down gets its violet outline. |
| 37 | `typography.headline` | `HEADLINE_SIZE_PX`, `_WEIGHT`, `_LINE_HEIGHT_PX` | 16 / 500 / 24 | title-medium 16 / 500 / 24, both versions | `v0:_md-sys-typescale.scss:264-267`; `C:tokens/TypeScaleTokens.kt:225-226`, `:231-232`, `:222-223` | `RIGHT` | no | none. The numbers are title-medium's; which step a section heading takes is platform-facts §2.19's mapping. |
| 38 | `icons.theme` | `ICON_THEME` | "material" | the project's name for the set it draws with, not an upstream string | platform-facts.md (§2.1.9); the font: `mw:tokens/_md-comp-icon.scss:23` | `RIGHT` | no | none |
| 39 | `icons.sizes.small` | `ICON_SMALL` | 16 | no general small size. 16 is the switch's icon; `v0`'s button icon 18, `lat`/Compose small button 20 | `v0:_md-comp-switch.scss:76`, `:122`; `v0:_md-comp-filled-tonal-button.scss:98`; `C:tokens/ButtonSmallTokens.kt:36-37` | `NO SOURCE` | no | Optional, but egui's `IconSizeContext::Small` fails where it is unstated. Keep 16, cited as the smallest icon token. |
| 40 | `icons.sizes.large` | `ICON_LARGE` | 32 | no general large size. `lat`/Compose large button 32; `v0` states no 32 | `lat:_md-comp-button-large.scss:27` "32px"; `C:tokens/ButtonLargeTokens.kt:36-37` | `NO SOURCE` | no | As small. Keep 32, cited as `lat`'s large button. |
| 41 | `toolbar.button` states | `toolbar` (unstated) | nothing | An app bar's action is the standard icon button: no container; hover **on-surface-variant at 0.08**, pressed at **0.12**, circle 40; icon 24 on-surface-variant, selected icon **primary**, selected layers `primary`; no outline | `v0:_md-comp-icon-button.scss:33`, `:44`, `:50-52`, `:59-72`, `:40-49`; that app bars hold icon buttons is the spec's convention, not a token | `WRONG` | no | Toolbar buttons get a hover and a pressed look of Material's. |
| 42 | `button.label` colour, HOVER, PRESSED | `button` | on-secondary-container | the same | `v0:_md-comp-filled-tonal-button.scss:55-56`, `:83-84`; `C:tokens/FilledTonalButtonTokens.kt:56-57`, `:68-69` | `RIGHT` | no | none |
| 43 | `slider.thumb` fill, HOVER | `slider` | primary | the same | `v0:_md-comp-slider.scss:58`; `C:tokens/SliderTokens.kt:97-98` | `RIGHT` | no | none |

## (2) Every other `(uncited)` value

The builder holds 111 distinct uncited keys (a colour key counts once for both schemes); the ones already in (1) are not repeated. A
script compared the keys of both tables with the `(uncited)` comments: none missing, none twice.

| # | home | builder constant/function | today | source gives | source (quote) | verdict | reader | visible effect |
|---|---|---|---|---|---|---|---|---|
| 44 | `window.inactive_title` colour | `window` | on-surface | no window-focus state in Material | no such token in `v0`, `lat`, `C` | `NO SOURCE` | no | Keep equal to the active title (nearest: `v0:_md-comp-top-app-bar-small.scss:38`). |
| 45 | `colors.window.foreground_muted` | `on_surface_variant` | #49454f / #cac4d0 | on-surface-variant, the supporting text's colour | `v0:_md-sys-color.scss` (light neutral-variant30, dark neutral-variant80); `v0:_md-comp-list.scss:196-197` | `RIGHT` | no | none |
| 46 | `list.header_label` colour | `on_surface_variant` | on-surface-variant | the same | `v0:_md-comp-data-table.scss:51-52` | `RIGHT` | no | none |
| 47 | `separator.color` | `outline_variant` | outline-variant | the same | `v0:_md-comp-divider.scss:25`; `C:tokens/DividerTokens.kt:24-25` | `RIGHT` | no | none |
| 48 | `input.field` stroke colour, FOCUSED | `input`, `c.primary` | primary | primary (its **width** is wrong, see C1) | `v0:_md-comp-outlined-text-field.scss:77`; `C:tokens/OutlinedTextFieldTokens.kt:126-127` | `RIGHT` | no | none |
| 49 | `tab.label` colour, SELECTED | `tab`, `c.primary` | primary | the same | `v0:_md-comp-primary-navigation-tab.scss:89-90`; `C:tokens/PrimaryNavigationTabTokens.kt:81-82` | `RIGHT` | no | none |
| 50 | `colors.accent.foreground` | `on_primary` | #ffffff / #381e72 | on-primary | `v0:_md-comp-filled-button.scss:57` | `RIGHT` | no | none |
| 51 | `button.label` colour, CHECKED | `on_secondary` | #ffffff / #332d41 | on-secondary; `v0` has no toggle | `lat:_md-comp-button-tonal.scss:95` | `RIGHT` | no | none |
| 52 | `button.body` fill | `secondary_container` | #e8def8 / #4a4458 | secondary-container | `v0:_md-comp-filled-tonal-button.scss:37`; `C:tokens/FilledTonalButtonTokens.kt:24-25` | `RIGHT` | no | none |
| 53 | selection text, selected segment's text, button label | `on_secondary_container` | #1d192b / #e8def8 | on-secondary-container: `v0` and Compose secondary10 #1d192b / secondary90; `lat` light secondary30 #4a4458 | `v0:_md-comp-menu.scss:37-38`, `_md-comp-outlined-segmented-button.scss:83-84`, `_md-comp-filled-tonal-button.scss:61`; `C:tokens/ColorLightTokens.kt:64-65` | `RIGHT` | no | none |
| 54 | `slider.track` fill, DISABLED | `disabled_container` | on-surface at 0.12 | the same | `v0:_md-comp-slider.scss:45-47`; `C:tokens/SliderTokens.kt:66-69` | `RIGHT` | no | none |
| 55 | `slider.thumb` fill, DISABLED | `disabled_content` | on-surface at 0.38 | the same | `v0:_md-comp-slider.scss:42-44`; `C:tokens/SliderTokens.kt:59-62` | `RIGHT` | no | none |
| 56 | `button.label`, `combo_box.label` colour, DISABLED | `disabled_content` | on-surface at 0.38 | the same | `v0:_md-comp-filled-tonal-button.scss:45-46`; `v0:_md-comp-outlined-select.scss:86-89` (platform-facts §2.24) | `RIGHT` | no | none |
| 57 | `checkbox.label`, `radio.label` colour, DISABLED | the comment at `disabled_content`; the value is `DISABLED_LABEL_OPACITY` | on-surface at 0.6, cited | Android's: on-background at `material_emphasis_medium` | `mdc:color/res/color/m3_primary_text_disable_only.xml:19` (read; the dimension 0.6 from the builder's citation) | `FIXED ALREADY` | no | none. Only the stale comment under `disabled_content` goes. |
| 58 | `colors.error` | `error`, `on_error` | #b3261e on #ffffff; dark #f2b8b5 on #601410 | error and on-error: error40/100, error80/20 | `v0:_md-sys-color.scss` roles `error`, `on-error`; `_md-ref-palette.scss:23`, `:20`, `:27`, `:21` | `RIGHT` | no | none |
| 59 | `layout.corner_radius`, `corner_radius_lg` | `CORNER_RADIUS`, `CORNER_RADIUS_LG` | 12, 16 | no global radius; shape steps 4, 8, 12 (medium), 16 (large), 28. Cards 12; fields, menus, tooltips 4 | `v0:_md-sys-shape.scss:29`, `:24`; `C:tokens/ShapeTokens.kt:70`, `:47` | `CHOICE` | no | Better: **keep**, cited as the medium and the large step: required fields, and Compose's `Shapes` uses the same names. They must not reach parts with a radius of their own (rows 10, C7). |
| 60 | `layout.border_width` | `BORDER_WIDTH` | 1 | 1, every enabled outline | `v0:_md-comp-outlined-text-field.scss:146`, `_md-comp-outlined-card.scss:59`, `_md-comp-divider.scss:26` | `RIGHT` | no | none |
| 61 | `layout.border_opacity` | `BORDER_OPACITY` | 0.12 | **1.0**: enabled outlines are opaque roles; 0.12 is the *disabled* outline's opacity | `v0:_md-comp-outlined-button.scss:71` (no opacity token) against `:38-39` "0.12" | `WRONG` | no | None: no connector multiplies by it. |
| 62 | `layout.shadow_enabled` | `SHADOW_ENABLED` | true | per component: menu level2, dialog level3; button, card, list, drawer, app bar level0 | `v0:_md-comp-menu.scss:32`, `_md-comp-dialog.scss:74`; `_md-comp-list.scss:40-41` | `CHOICE` | no | Better: **keep true** (Material does cast shadows) and state "no shadow" on the parts at level0 that state none (row 10, C7). |
| 63 | `layout` gaps and margins | `WIDGET_GAP`, `CONTAINER_MARGIN`, `WINDOW_MARGIN`, `SECTION_GAP` | 6, 6, 10, 18 | no layout token in `v0` or `lat`; no general gap in Compose | token file lists; platform-facts §2.20; m3.material.io's spacing page answers "This website requires JavaScript" | `NO SOURCE` | no | The values are the old shared community block. All four are optional: unstate them, the toolkit's own spacing then holds. Moves the showcases' spacing. |
| 64 | `checkbox.indicator` size | `CHECKBOX_INDICATOR_SIZE` | 18 | `v0` 18; Compose draws 20 while its styling flag is off | `v0:_md-comp-checkbox.scss:32`; `C:tokens/CheckboxTokens.kt:27-28` 18; `C:ComposeMaterial3Flags.kt:49` "isCheckboxStylingFixEnabled: Boolean = false" | `RIGHT` | no | none |
| 65 | `checkbox.label_gap`, `radio.label_gap` | `CHECKBOX_LABEL_GAP` | 8 | no label in either implementation | `v0:_md-comp-checkbox.scss` (no label token) | `NO SOURCE` | no | Required, cannot be unstated. Would be settled by a render of mdc's `MaterialCheckBox` (visible box to text). |
| 66 | `tooltip.panel.padding` top, bottom | `TOOLTIP_PADDING_VERTICAL` | 4 | 4 | `C:Tooltip.kt:1454-1455`; `v0`: none | `RIGHT` | no | none |
| 67 | `input.field.min_size[1]` | `INPUT_MIN_HEIGHT` | 56 | 16 + 24 + 16 = 56 | `mw:tokens/_md-comp-outlined-text-field.scss:141-142`; `lat:_md-comp-outlined-text-field.scss:26`; `C:tokens/OutlinedTextFieldTokens.kt:27-28` | `RIGHT` | no | none |
| 68 | `input.text` size | `INPUT_FONT_SIZE_PX` | 16 | body-large 16 | `v0:_md-comp-outlined-text-field.scss:101`; `C:tokens/OutlinedTextFieldTokens.kt:162-163` | `RIGHT` | no | none |
| 69 | `input`, `text_area` padding top, bottom | `INPUT_PADDING_VERTICAL`, `TEXT_AREA_PADDING_VERTICAL` | 15 | 16 from the edge less the 1 px outline laid over it = 15 from the stroke | `mw:tokens/_md-comp-outlined-text-field.scss:141-142`; `v0:…:146` | `RIGHT` | no | none |
| 70 | `slider` groove and handle | `SLIDER_TRACK_HEIGHT`, `SLIDER_THUMB_DIAMETER` | 4, 20 | `v0` 4 and 20 x 20; Compose and `lat` 16 and a 4 x 44 bar | `v0:_md-comp-slider.scss:38`, `:64`, `:54`, `:57`; `C:tokens/SliderTokens.kt:110-111`, `:94-95`, `:88-89` | `RIGHT` | no | none; the largest change M2d will bring |
| 71 | `progress_bar.track` height | `PROGRESS_BAR_TRACK_HEIGHT` | 4 | 4 | `v0:_md-comp-linear-progress-indicator.scss:40`, `:29`; `C:tokens/LinearProgressIndicatorTokens.kt:48-49` | `RIGHT` | no | none |
| 72 | `progress_bar.track.min_size[0]` | `PROGRESS_BAR_MIN_WIDTH` | 100 | **80** (Compose: a default width of 240, no minimum) | `mw:progress/internal/_linear-progress.scss:46` "min-width: 80px"; `C:ProgressIndicator.kt:1030-1031` | `WRONG` | no | Only a bar squeezed below 100 px. |
| 73 | `progress_bar.track` stroke | `PROGRESS_BAR_BORDER_WIDTH` | 0 | no outline token | `v0:_md-comp-linear-progress-indicator.scss:27-42` | `RIGHT` | no | none |
| 74 | `splitter.divider_width` | `SPLITTER_DIVIDER_WIDTH` | 4 | `v0`: none; drag handle 4 (in a 24 wide container) | `lat:_md-comp-drag-handle.scss:34` "$width: 4px"; `C:tokens/DragHandleTokens.kt:67-68` | `RIGHT` | no | none |
| 75 | `spinner.min_diameter` | `SPINNER_MIN_DIAMETER` | 16 | no minimum. The smallest spinner Material draws is pull-to-refresh's, 16 | `C:pulltorefresh/PullToRefresh.kt:897` "SpinnerSize = 16.dp" | `NO SOURCE` | no | Required. Keep 16 with that citation. |
| 76 | `tab.tab.min_size[1]` | `TAB_MIN_HEIGHT` | 48 | 48 | `v0:_md-comp-primary-navigation-tab.scss:53`; `C:tokens/PrimaryNavigationTabTokens.kt:39-40` | `RIGHT` | no | none |
| 77 | `tab.indicator` thickness, side | `TAB_INDICATOR_WIDTH`, `TAB_INDICATOR_SIDE` | 3, bottom | the same | `v0:_md-comp-primary-navigation-tab.scss:38`; `mw:tabs/internal/_tab.scss:100` "inset: auto 0 0 0" | `RIGHT` | no | none |
| 78 | `sidebar.item_label` weight | `SIDEBAR_FONT_WEIGHT` | 500 | label-large 500. (Compose's drawer item sets no text style, so it renders body-large 400.) | `v0:_md-comp-navigation-drawer.scss:131-132`; `C:tokens/NavigationDrawerTokens.kt:106-107` | `RIGHT` | no | none |
| 79 | `toolbar.bar` stroke, shadows | `TOOLBAR_BORDER_WIDTH`, `Shadows(None)` | 0, none | no outline token; elevation level0 | `v0:_md-comp-top-app-bar-small.scss:33-66`, `:35` | `RIGHT` | no | none |
| 80 | `popover.panel.padding` top, bottom | `POPOVER_PADDING_VERTICAL` | 8 | the menu's 8 | `mw:tokens/_md-comp-menu.scss` `top-space`, `bottom-space` 8px; `mw:list/internal/_list.scss:38` "padding: 8px 0" | `RIGHT` | no | none |
| 81 | `switch` geometry | `SWITCH_*` | 52, 32, 16, 24 | 52, 32, corner-full (16), 24 | `v0:_md-comp-switch.scss:92`, `:89`, `:91`, `:63-64`; `C:tokens/SwitchTokens.kt:122-123`, `:113-114`, `:119-120`, `:74-78` | `RIGHT` | no | none |
| 82 | `dialog.panel` width limits | `DIALOG_MIN_WIDTH`, `DIALOG_MAX_WIDTH` | 280, 560 | the same in both | `mw:dialog/internal/_dialog.scss:42`, `:40`; `C:AlertDialog.kt:409-412` | `RIGHT` | no | none |
| 83 | `dialog.panel.min_size[1]` | `DIALOG_MIN_HEIGHT` | 140 | `mw` 140; Compose none | `mw:dialog/internal/_dialog.scss:41`; `C:AlertDialog.kt:147` | `RIGHT` | no | none |
| 84 | `dialog.button_gap`, `button_order` | `DIALOG_BUTTON_GAP`, `DIALOG_BUTTON_ORDER` | 8, primary right | 8; the confirming button last in a row | `mw:dialog/internal/_dialog.scss:216-217`; `C:AlertDialog.kt:414-415`, `:388-389` "The confirm button comes … AFTER the dismiss button when stacked horizontally" | `RIGHT` | no | none |
| 85 | `dialog.title` weight | `DIALOG_TITLE_WEIGHT` | 400 | headline-small 400 | `v0:_md-comp-dialog.scss:95-96`, `_md-sys-typescale.scss:178` | `RIGHT` | no | none |
| 86 | `dialog.panel.padding` top, bottom | `DIALOG_PADDING_VERTICAL` | 24 | 24, 24 | `mw:dialog/internal/_dialog.scss:111`, `:218` | `RIGHT` | no | none |
| 87 | `combo_box.field.padding` top, bottom, trailing | `COMBO_BOX_PADDING_VERTICAL`, `_RIGHT` | 15, 11 | 16 and 12 from the edge less the 1 px outline | `mw:tokens/_md-comp-outlined-field.scss:127`, `:235`, `:240-241` | `RIGHT` | no | none |
| 88 | `segmented_control.segment.min_size[1]` | `SEGMENT_HEIGHT` | 40 | 40 | `v0:_md-comp-outlined-segmented-button.scss:34`; `C:tokens/OutlinedSegmentedButtonTokens.kt:25-26` | `RIGHT` | no | none |
| 89 | `expander.header.min_size[1]` | `EXPANDER_HEADER_HEIGHT` | 48 | no expander. The builder's own rule, a full-width list row, gives **56** | `v0:_md-comp-list.scss:156-157` "one-line-container-height … 56px"; `C:tokens/ListTokens.kt:180-181` | `NO SOURCE` | no | Better under the row rule: 56 (or unstated: it is optional). Headers 8 px taller. |
| 90 | `expander.arrow` size | `EXPANDER_ARROW_SIZE` | 12 | no expander. A row's trailing icon: **24** | `v0:_md-comp-list.scss:224` "24px" | `NO SOURCE` | no | Better under the row rule: 24. 12 is half of every Material icon size; the arrow doubles. |

## Body size: what each text uses

The model has one body size and a font per widget. Today a widget whose font has no size of its own takes `FONT_SIZE_PX`.

| text | `v0` / material-web | Compose (beta02 = 1.5.0) | must state, if the body becomes 16 |
|---|---|---|---|
| plain text | no default (classes only) | 16 / 24, `C:MaterialTheme.kt:113`; `C:Text.kt:122` "LocalTextStyle.current" | - |
| button | label-large 14 (`v0:_md-comp-filled-tonal-button.scss:65`) | labelLarge 14 (`C:Button.kt:169`) | 14 |
| text field, select | body-large 16 (`v0:_md-comp-outlined-text-field.scss:101`) | ambient, 16 (`C:OutlinedTextField.kt:159`) | has 16 already |
| menu item | label-large 14 (`v0:_md-comp-outlined-select.scss:50-55`); `md-menu-item` itself draws the list item's 16 (`mw:tokens/_md-comp-menu-item.scss`, its `$new-tokens` from the list item) | labelLarge 14 (`C:Menu.kt:2054`, `:2172`) | 14 |
| list row | body-large 16 (`v0:_md-comp-list.scss:96-97`) | BodyLarge 16 (`C:tokens/ListTokens.kt:126-127`) | nothing. **Today's 14 is wrong in both versions** |
| table row | body-medium 14 (`v0:_md-comp-data-table.scss:78-79`) | no table | 14 under `ListVariant::Table` |
| table header | title-small 14 (`v0:_md-comp-data-table.scss:57-58`) | no table | 14 |
| tab | title-small 14 (`v0:_md-comp-primary-navigation-tab.scss:105-106`) | TitleSmall 14 (`C:Tab.kt:105`) | 14 |
| drawer item | label-large 14 (`v0:_md-comp-navigation-drawer.scss:116`) | token LabelLarge 14, but the item sets no style, so 16 is drawn | 14 |
| segment | label-large 14 (`v0:_md-comp-outlined-segmented-button.scss:48`) | LabelLarge 14 (`C:SegmentedButton.kt:389`) | 14 |
| dialog body | body-medium 14 (`v0:_md-comp-dialog.scss:103-104`) | BodyMedium 14 (`C:AlertDialog.kt:352`) | 14 |
| check box, radio, switch label | no token; mdc body-medium 14 | no label | 14 |
| tooltip | body-small 12 | BodySmall 12 (`C:Tooltip.kt:394`) | has 12 already |
| popover, expander title, status bar, link, window title | none | ambient, 16 | - |

If the body stays 14, `list.item_label` still needs its own 16 (14 for a table).

## (3) Found besides: not disputed, not `(uncited)`

| # | home | today | source | verdict |
|---|---|---|---|---|
| C1 | `input.field`, `text_area.field` stroke width, FOCUSED | 1 (`layout.border_width`) | 2: `v0:_md-comp-outlined-text-field.scss:78`, `C:tokens/OutlinedTextFieldTokens.kt:129-130` (`lat` 3) | WRONG: 2 |
| C2 | `input`, `text_area`, `combo_box` stroke, DISABLED | unstated, so the full-strength rest outline | on-surface at 0.12, 1 px: `v0:_md-comp-outlined-text-field.scss:39-41`, `_md-comp-outlined-select.scss:98-101` | WRONG |
| C3 | `switch.thumb` fill, `DISABLED \| CHECKED` | on-surface at 0.38 | `surface` opaque, #fef7ff / #141218: `v0:_md-comp-switch.scss:31-32`, `C:tokens/SwitchTokens.kt:24-27` | WRONG. `tests.rs` asserts that it equals the unchecked one; 0.7.2 had one field, the rule model can hold both. Also unstated: hovered handle on-surface-variant (off, `:108-109`) and primary-container (on, `:65-66`), pressed handle 28 (`:51-52`) |
| C4 | `menu` fonts, height, separator | right, cited to `lat:_md-comp-menu.scss` | the same in `v0:_md-comp-outlined-select.scss:45`, `:47`, `:50-71` | re-cite, so the menu is on `v0` |
| C5 | flat button | disabled container on-surface at 0.1 (`lat`), pressed layer 0.12 (`v0`) under a `lat` citation | `v0:_md-comp-text-button.scss:34-38`: no container, disabled or not, pressed 0.12 (`:67-70`). In `lat` pressed is 0.1 (`lat:_md-sys-state.scss:27`) | two versions mixed in one widget. On `v0`: disabled container **transparent**, pressed 0.12 |
| C6 | `spinner.diameter` ("the outer diameter") | 48 | 48 is the box; the ring is inset by 4 on each side, so **40** across: `mw:progress/internal/_circular-progress.scss:31`, `:75`, `:97`, `mw:tokens/_md-comp-circular-progress.scss` "$size-without-padding". Compose and `lat` 40 too (`C:tokens/CircularProgressIndicatorTokens.kt:33-34`) | WRONG: 40, stroke 4 right |
| C7 | `window.frame`, `sidebar.container`, `status_bar.bar`, `expander.container` | the default border 1 px on all sides; the frame and the expander also the default radius and shadow | Material: no window frame, no status bar, no expander; the drawer has no outline and level0 (`v0:_md-comp-navigation-drawer.scss:162-163`) | the list's frame again, from 0.7.2's border inheritance. Drawer: WRONG, no stroke. The other three: NO SOURCE, unstated is correct |
| C8 | `toolbar.button_label` size | 22, the app bar's *title* (title-large) | a text button is label-large 14 / 500 (`v0:_md-comp-text-button.scss`, `label-text`) | the field means the buttons' text: 14 / 500 fits it, 22 is a title |
| C9 | `list.row` height | unstated | one-line row 56 (`v0:_md-comp-list.scss:156-157`), table row 52 (`v0:_md-comp-data-table.scss:68`) | a source exists |
| C10 | shadow geometry (todo "0.8.0's shadows") | none stated | material-web computes it: level 2 = key 0 1 2 0 at 0.3 + ambient 0 2 6 2 at 0.15; level 3 = 0 1 3 0 + 0 4 8 3 (`mw:elevation/internal/_elevation.scss`, the comments over the key and the ambient shadow) | a source exists (menu level2, dialog level3) |
| C11 | `RoleOrigin::Harmonized` on warning, success, info | claimed by `roles` | the constants are not harmonized and do not change under a seed | the label is untrue |

## The display names and M2d

- `Preset::Material3.display_name()` is "Material". The entry changes it to "Material 3" **when M2d rewrites the preset**.
- M2d (D6 in the archived code review plan) replaces `v0` by what Compose's `MaterialTheme` renders at a **stable** release, for
  `material-3`, and adds `material-3-expressive`. It waited for one thing: "Step 13 waits for that release" (the findings ledger,
  *M2d release pin*), Compose Material 3 **1.5.0**, which **came out on 2026-11-18**. The wait is over.
- What it means for 0.8.3: the `v0` values marked RIGHT or "keep" above that Compose draws otherwise change with M2d, so they are
  not worth a change now: button minimum width 58 and padding 8, slider 16 and 4 x 44, slider and progress track
  secondary-container, round progress ends, check box box 20, menu padding 12, drop-down minimum width 280, no dialog height limits,
  pressed opacity 0.1, drawer text 16. Everything marked WRONG from a `C:` source (scroll bar, link, text selection, body size) is
  already M2d's value, and no work is done twice.
- 0.8.3 does not need the rename. If 0.8.3 is M2d instead of a correction of the `v0` look, the rows with both values give its
  start; the ledger's 50 *differs* rows (at 1.5.0-beta01) hold the rest. This is a scope question, not a fact.

## Counts

| verdict | (1) rows | (1) uncited keys in them | (2) rows | (2) uncited keys |
|---|---|---|---|---|
| `WRONG` | 15 | 7 | 2 | 2 |
| `RIGHT` | 8 | 11 | 36 | 57 |
| `NO SOURCE` | 11 | 13 | 6 | 9 |
| `CHOICE` | 5 | 8 | 2 | 3 |
| `FIXED ALREADY` | 4 | 0 | 1 | 1 |
| total | 43 | 39 | 47 | 72 |

Section (3) adds 11 findings outside both counts.

## Wrong `docs/platform-facts.md` cells (Material column)

| section, row | says | source says |
|---|---|---|
| §2.1.1 `size`, `line_height` | body-medium 14, 1.43, as the default | no such default in `v0`; Compose body-large 16, 1.5 (row 1) |
| §2.1.3 `link_color`; §2.28 `font.color`, `underline_enabled`, `hover_text_color`, `active_text_color`, `hover_background` | (none) | Compose: `primary`, underlined, unchanged when hovered or pressed, no background (rows 20-27) |
| §2.1.3 `text_selection_background`; §2.4 `selection_background` | (none) | Compose: `primary` at 0.4 (row 11) |
| §2.1.8 `small` | "no 16 dp icon token" | the switch's icon is 16 (`v0:_md-comp-switch.scss:76`, `:122`) |
| §2.6 `font.size` | "v0_192 has no menu-item type token" | `outlined-select` `menu-list-item-label-text` = label-large 14 (`v0:_md-comp-outlined-select.scss:50-71`) |
| §2.8, every row but the hover and pressed colours | "M3 has no scrollbar component" | Compose's `NonInteractiveScrollbarDefaults` (rows 12-17) |
| §2.10 `min_width` | (app-defined), no token | material-web `min-width: 80px` (row 72) |
| §2.13 `button_hover_background`, `button_active_background`, `button_checked_background` | ❓ | the standard icon button (row 41) |
| §2.15 `border.color`, `border.line_width`, `border.corner_radius` | none, 0, 0; of the table only the row divider | right for the list; the table's container has `outline-color` outline-variant, `outline-width` 1, `container-shape` 4 (`v0:_md-comp-data-table.scss:34`, `:66-67`) |
| §2.23 `diameter` | 48 | the box; the ring is 40 (C6) |
| §2.24 `open_border_color` | ❓ | `primary`, 2 px (row 36) |

§2.15 `disabled_text_color` (0.3) is right; the builder's citation of the same lines is not (row 28).

## Not verified

- How gpui, egui and iced resolve the family name "monospace" on each OS (row 3): a test in each toolkit.
- `checkbox.label_gap`: a render of mdc's `MaterialCheckBox`.
- A published layout gap or margin of Material 3: m3.material.io needs JavaScript; a browser read of its layout pages would settle it.
- `material_emphasis_medium` = 0.6 and the AOSP chain of `DISABLED_LABEL_OPACITY`: the selector was read, the rest taken from the
  builder's citations.
- The citations that are neither disputed nor uncited were not all re-read; section (3) is what the reading of the same files showed.
- "Visible effect" is read from the builder and the connectors' code; nothing was built or drawn.
- The m3 spec's own names for the default small and large icon, a section heading's step, and which button an app bar holds.
