# macOS: what is painted from the accent, as constants (0.8.4, unit M2)

Made with [fit_accents_macos.py](fit_accents_macos.py); its whole output is
[fit_accents_macos.out](fit_accents_macos.out). Input: the painted pixels
([macos-run-e-accents.toml](measured/macos-run-e-accents.toml)) and the reported NSColors
([macos-run-e-nscolors.toml](measured/macos-run-e-nscolors.toml)) of run E, MAC-50 in
[macos-rows.md](measured/macos-rows.md). It serves macos.md 29, 35 and 40, backlog 877, 5821 and 5863, limits L190, L191,
L192, L194 and L196.

**How to read it.** The accent is the reported `controlAccentColor` of the scheme. Differences are in 1/255, the greatest over
all accents, channels and rows of pixels; the tolerance is 2 (specification §5). "Left out" is the fit made without one
accent, in turn, and the greatest difference it then has for that one: what an accent outside Apple's may get. A mix is
`accent.mix_srgb(with, t)`. A line is `s * channel + o` on channels of 0 to 255, rounded and clamped to 0..255. Multicolour
paints as blue, so eight accents differ. A highlight colour of the user's own (`highlight-red`) changes the selection of
text and the caret, nothing else.

macOS 15 is `macos-monterey` (12 to 14 were not captured), 26 is `macos-tahoe`, 27 the new preset.

## 1. The result in short

- **macOS 26 and 27: formulas** for every part but the highlighted menu row of 26.
- **macOS 15: no formula** for any painted part; even with graphite apart the best of them misses by 17 to 35, and a left-out accent by 24 or more. So tables: §3.
- **The colours AppKit reports** (selection, selection of text, focus ring, caret) are the same on 15, 26 and 27 and follow
  formulas, but for the focus ring in light, where graphite alone is an exception (§6).
- An accent of the user's own where only a table exists takes the reported colour (specification §5).

The accents, as 15, 26 and 27 report them (the key of the tables):

| scheme | graphite | red | orange | yellow | green | blue | purple | pink |
|---|---|---|---|---|---|---|---|---|
| light | #989898 | #e0383e | #f7821b | #ffc726 | #62ba46 | #007aff | #953d96 | #f74f9e |
| dark | #8c8c8c | #ff5257 | #f7821b | #ffc600 | #62ba46 | #007aff | #a550a7 | #f74f9e |

## 2. Formulas

### 2.1 Reported colours: every preset

| model | light | greatest (left out) | dark | greatest (left out) |
|---|---|---|---|---|
| `roles.selection.background` | line s 0.941, o -15.0 | 0 (0) | line s 0.900, o -20.7 | 1 (1) |
| `roles.text_selection.background` | mix 0.702 to #ffffff | 0 (1) | mix 0.702 to #5a5a5a | 1; as line s 0.298, o +63.0: 0 (1) |
| `roles.focus_ring` | §6 | | line s 1.178, o +27.7, alpha 7f | 1 (2) |
| `roles.caret` | the accent | 0 | the accent | 0 |

### 2.2 macOS 26 and 27

Alpha is ff unless named. Light mixes go to #000000, dark ones to #ffffff, unless another colour is named.

| model | light | dark | greatest on 26, on 27 (light; dark) |
|---|---|---|---|
| `button.body(DEFAULT)`, `progress_bar.fill`, `toolbar.button(CHECKED)` | the accent | the accent | 0, 0; 0, 0 |
| `button.body(DEFAULT\|PRESSED)` | mix 0.099 | mix 0.097 | 0, 0; 0, 0 (one constant 0.098 for both: 1) |
| `checkbox.indicator(CHECKED)` and `(INDETERMINATE)`, `radio.indicator(CHECKED)`, `segmented_control.segment(SELECTED)`, `slider.active_track` | mix 0.025 (`BUTTON_CHECKED_MIX`) | mix 0.025 | 1, 1; 2, 1 |
| the same, `PRESSED` | mix 0.12 (`BUTTON_CHECKED_PRESSED_MIX`) | mix 0.12 | 1, 1; 2, 1 |
| `switch.track(CHECKED)` | mix 0.025 | mix 0.031 to #c2c2c2 (line s 0.969, o +6.0) | 2, 2; 2, 1 |
| `switch.track(CHECKED\|PRESSED)` | mix 0.124 | mix 0.126 to #f4f4f4 (line s 0.874, o +30.8) | 1, 2; 2, 2 |
| `toolbar.button(CHECKED\|PRESSED)`, 26 | line s 1, o -25 | line s 1, o +35 | 0; 0 |
| `toolbar.button(CHECKED\|PRESSED)`, 27 | line s 1, o -20 | line s 1, o +20 | 0; 0 |
| `checkbox.indicator(CHECKED\|DISABLED)`, `radio.indicator(CHECKED\|DISABLED)`, 26 | mix 0.04 (`BUTTON_CHECKED_DISABLED_MIX`), alpha 70 (0.44) | mix 0.04, alpha 70 | 2; 2 |
| the same, 27 | #00000013, no accent | #ffffff13, no accent | measured |
| `switch.track(CHECKED\|DISABLED)`, 26 | mix 0.067 to #222222, alpha 72 | mix 0.057 to #cacaca, alpha 72 | 2; 2 |
| `switch.track(CHECKED\|DISABLED)`, 27 | mix 0.051, alpha b4 | mix 0.062 to #bdbdbd, alpha b5 | 2; 2 |
| `menu.item(HOVER)`, 26 | table, §3.1 | table, §3.1 | |
| `menu.item(HOVER)`, 27 | the accent, opaque | the accent, opaque | 0; 0 |

The existing constants hold for the boxes, circles, segments and sliders of both systems under every accent: what
`drop_accent_measurements` drops for the pressed check box, the disabled one and the pressed slider can be computed.
The switch needs its own constants in dark. The arrows of a pop-up button of 26 take no accent (#000000db / #ffffffdb), nor does
the filled part of a disabled slider. A left-out accent is missed by at most 2 by every fit taken.

### 2.3 macOS 15: parts that take no accent

| model | light | dark |
|---|---|---|
| `segmented_control.segment(SELECTED)`, `PRESSED` | #ffffff, #f0f0f0 | #e3e3e35a, #fdfdfd65 |
| `toolbar.button(CHECKED)`, `PRESSED` | #dfdfdf, #b9b9b9 | #414141, #676767 |
| `checkbox.indicator(CHECKED\|DISABLED)`, `radio.indicator(CHECKED\|DISABLED)` (middle row) | #f2f2f280, #f3f3f380 | #ffffff21, #ffffff20 |

The disabled slider's filled part takes none either (MAC-50.4). In light the preset states #ffffff80 for the disabled box and circle
that are on: the enabled #ffffff at half alpha, as MAC-CTL-2.1 reads it; the table's two light values are the fit over a column whose
middle rows read #fbfbfb80 and whose ends are darker.

## 3. Tables

### 3.1 One colour

macOS 15 (`macos-monterey`); alpha is ff unless written:

| model | graphite | red | orange | yellow | green | blue | purple | pink |
|---|---|---|---|---|---|---|---|---|
| `slider.active_track`, rest and `PRESSED`, light | #969696 | #dd2128 | #f67100 | #f0b402 | #43af21 | #0a82ff | #a21ca6 | #eb5199 |
| `slider.active_track`, rest and `PRESSED`, dark | #ffffff8d | #ee4044 | #f47300 | #eab004 | #4cb12d | #177be5 | #cc2ecb | #e64b91 |
| `progress_bar.fill`, light | #969696 | #de2128 | #f67100 | #f1b403 | #44af22 | #0b82ff | #a31ca7 | #ec5199 |
| `progress_bar.fill`, dark | #ffffff8d | #ef4045 | #f57300 | #eab005 | #4cb22e | #187be6 | #cd2ecc | #e64b92 |
| `menu.item(HOVER)`, light | #a1a1a1d8 | #dc2028bf | #f67100bf | #f0b403bf | #43af21bf | #0b82ffbf | #a31ca6bf | #eb5198bf |
| `menu.item(HOVER)`, dark | #737373d2 | #ef4044bf | #f47300bf | #eab004bf | #4cb22dbf | #177be4bf | #cc2dcbbf | #e64b92bf |

One table for the slider and the progress bar stays within 1. The menu row's colour is the slider's too (within 1) at alpha bf, but for graphite.

macOS 26 (`macos-tahoe`):

| model | graphite | red | orange | yellow | green | blue | purple | pink |
|---|---|---|---|---|---|---|---|---|
| `menu.item(HOVER)`, light | #a2a2a2d7 | #dc2028bf | #f67100bf | #f0b403bf | #43af21bf | #0b82ffbf | #a31ca6bf | #eb5198bf |
| `menu.item(HOVER)`, dark | #757575d2 | #ef4044bf | #f47300bf | #eab004bf | #4cb22dbf | #1769e6bf | #cc2dcbbf | #e64b92bf |

### 3.2 Gradients of macOS 15

`PaintLayer::LinearGradient`, offsets from the top (0) to the bottom (1) of the part. A third stop stands where a channel
reaches 0 or 255, or where the column goes flat; where the first offset is above 0 or the last below 1, the colour stays flat
beyond it. In dark the top row of the button, and in the switch three rows at each end, are a lighter line or an inner shadow
and are not part of the gradient.

**G1**, light: `button.body(DEFAULT)`, `checkbox.indicator(CHECKED)`, `checkbox.indicator(INDETERMINATE)`, `radio.indicator(CHECKED)`, `combo_box.arrow_button`. Greatest difference 2.

| accent | stops, top to bottom |
|---|---|
| graphite | 0: #8f8f8f, 1: #7b7b7b |
| red | 0: #e23f45, 1: #db171d |
| orange | 0: #f68522, 0.76: #f67100, 1: #f66b00 |
| yellow | 0: #f3be26, 0.79: #f0b400, 1: #efb100 |
| green | 0: #5dbb40, 1: #3aab18 |
| blue | 0: #2c93ff, 0.98: #0079ff, 1: #0079ff |
| purple | 0: #b03bb3, 1: #9f12a2 |
| pink | 0: #ed69a7, 1: #ea4a94 |

**G2**, light: `switch.track(CHECKED)`. Greatest difference 1.

| accent | stops, top to bottom |
|---|---|
| graphite | 0: #797979, 1: #8f8f8f |
| red | 0: #db1319, 1: #e13e45 |
| orange | 0: #f56900, 0.32: #f67200, 1: #f78422 |
| yellow | 0: #f0b000, 0.28: #f1b400, 1: #f2be25 |
| green | 0: #37aa13, 1: #5dba3f |
| blue | 0: #0078ff, 0.1: #007aff, 1: #2b93ff |
| purple | 0: #9d0d9f, 1: #af3bb3 |
| pink | 0: #ea4792, 1: #ed69a6 |

**G3**, light: `button.body(DEFAULT|PRESSED)`, `checkbox.indicator(CHECKED|PRESSED)`, `checkbox.indicator(INDETERMINATE|PRESSED)`, `radio.indicator(CHECKED|PRESSED)`. Greatest difference 2.

| accent | stops, top to bottom |
|---|---|
| graphite | 0: #7b7b7b, 1: #676767 |
| red | 0: #cd2930, 0.6: #ca141a |
| orange | 0: #e26e0d, 0.35: #e26800, 0.6: #e26300 |
| yellow | 0: #dea810, 0.39: #dda600, 1: #dca300 |
| green | 0: #48a528, 0.6: #369e15 |
| blue | 0: #177feb, 0.55: #0071eb, 1: #0065eb |
| purple | 0: #9a259d, 0.6: #931096 |
| pink | 0: #da5392, 0.65: #d74388 |

**G4**, light: `switch.track(CHECKED|PRESSED)`. Greatest difference 2.

| accent | stops, top to bottom |
|---|---|
| graphite | 0: #656565, 1: #7b7b7b |
| red | 0.35: #ca1419, 1: #cc242c |
| orange | 0: #e36000, 0.7: #e36700, 1: #e36a0a |
| yellow | 0: #dea300, 0.64: #dea500, 1: #dda60d |
| green | 0.4: #349e14, 1: #45a527 |
| blue | 0: #0064eb, 0.51: #0072eb, 1: #187feb |
| purple | 0.4: #931095, 1: #97219e |
| pink | 0.3: #d74287, 1: #d95090 |

**G5**, dark: `button.body(DEFAULT)`, `combo_box.arrow_button`. Greatest difference 2.

| accent | stops, top to bottom |
|---|---|
| graphite | one colour, #ffffff80, no gradient |
| red | 0: #f24045, 1: #d4383c |
| orange | 0: #f87400, 1: #d96600 |
| yellow | 0: #edb304, 1: #d09c04 |
| green | 0: #4cb42d, 1: #439d28 |
| blue | 0: #187ce8, 1: #146ccc |
| purple | 0: #cf2ece, 1: #b528b4 |
| pink | 0: #ea4c93, 1: #cc4281 |

**G6**, dark: `checkbox.indicator(CHECKED)`, `checkbox.indicator(INDETERMINATE)`, `radio.indicator(CHECKED)`. Greatest difference 2.

| accent | stops, top to bottom |
|---|---|
| graphite | one colour, #ffffff80, no gradient |
| red | 0: #f24245, 1: #d4383c |
| orange | 0: #f87500, 1: #d96500 |
| yellow | 0: #eeb305, 1: #cf9b03 |
| green | 0: #4db42d, 1: #429d28 |
| blue | 0: #176cea, 1: #145dcc |
| purple | 0: #cf2fce, 1: #b528b4 |
| pink | 0: #ea4c94, 1: #cc4381 |

**G7**, dark: `switch.track(CHECKED)`. Greatest difference 2.

| accent | stops, top to bottom |
|---|---|
| graphite | one colour, #ffffff80, no gradient |
| red | 0: #d1383c, 1: #f14045 |
| orange | 0: #d66500, 1: #f77400 |
| yellow | 0: #cd9c04, 1: #ebb104 |
| green | 0: #429b27, 1: #4cb32d |
| blue | 0: #145cca, 1: #176be9 |
| purple | 0: #b328b1, 1: #cd2ece |
| pink | 0: #c9417f, 1: #e84c93 |

**G8**, dark: `button.body(DEFAULT|PRESSED)`, `checkbox.indicator(CHECKED|PRESSED)`, `checkbox.indicator(INDETERMINATE|PRESSED)`, `radio.indicator(CHECKED|PRESSED)`. Greatest difference 2.

| accent | stops, top to bottom |
|---|---|
| graphite | one colour, #ffffff9e, no gradient |
| red | 0: #ff4f57, 1: #ef464d |
| orange | 0: #ff7d00, 0.38: #ff7900, 1: #f37300 |
| yellow | 0: #fabb12, 1: #e9ad0d |
| green | 0: #5dc23c, 1: #53b333 |
| blue | 0: #257df6, 1: #1e71e5 |
| purple | 0: #d93cdb, 1: #cb34cd |
| pink | 0: #f75aa4, 1: #e65197 |

**G9**, dark: `switch.track(CHECKED|PRESSED)`. Greatest difference 2.

| accent | stops, top to bottom |
|---|---|
| graphite | one colour, #ffffff9e, no gradient |
| red | 0: #ed464d, 1: #fe4e56 |
| orange | 0: #f27300, 0.7: #ff7900, 1: #ff7c00 |
| yellow | 0: #e8ad0d, 1: #f9bb10 |
| green | 0: #53b234, 1: #5cc13b |
| blue | 0: #1f71e4, 1: #247bf5 |
| purple | 0: #ca35ca, 1: #d73adc |
| pink | 0: #e55096, 1: #f659a4 |

**`switch.track(CHECKED|DISABLED)`**: the stops of `switch.track(CHECKED)` (G2, G7) at alpha 80, greatest difference 2 in both
schemes; graphite in dark is #ffffff40.

### 3.3 The checked toggle of macOS 15 (backlog 5863, macos.md 35)

`button.body(CHECKED)` paints the gradient of the default button: G1 in light and G5 in dark, `CHECKED|PRESSED` G3 and G8.
Read from the captures of run 41006842699 (macOS 15.7.9, commit 4ee2b529, rc1's U141), control `regular-toggle_on` against the
default button beside it: no row but the first and last differs by more than 2, in light and dark, at rest and pressed, under
the default and the red accent. The six other accents were not captured on a toggle: that they follow the default button too
is a conclusion from these two.

In a window that is not key (default accent only) the checked toggle is #e5e5e5 in light and #ffffff80 in dark, pressed about
#d6d6d6 and #ffffff9e.

**Two readings differ.** The dark default button in blue, and the toggle with it, read #1769e6 to #145fcd (pressed #249ff4)
on 15.7.9; run E, 15.8.3, read #177ae4 to #146ecd (pressed #247bf3), a difference of up to 17 (pressed 38) in green. Red is equal within 1 to 2 in
both. The cause is not known; within run E the check
box (G6) has the first blue and the button (G5) the second. Run E's values stand here, as the newer ones.

## 4. Limits

| limit | result |
|---|---|
| L190, the pressed box and circle of 15 | G3 (light) and G8 (dark) |
| L191, the unchecked box of 15, dark | gradient of white, #ffffff21 at 0 to #ffffff49 at 1, greatest difference 2. The first row is a lighter line, #ffffff2e, left out |
| L192, the box's edges of 15, light | no fit: a stroke per side. Two readings exist, both in the preset's comments: at 1x (run 45198750893) top #bcbcbc, pressed #b3b3b3, sides and bottom #d1d1d1, pressed #c7c7c7; at 2x (run 40348854007) top #c3c3c3, sides and bottom #d6d6d6, at rest alone. Only the 1x run has both states |
| L194, the ring of a titled toolbar button of 15 at rest | 1 px of #0000000d in light, #ffffff0d in dark (MAC-17.2); run E reads #dfdfdf and #414141 on the window, as before. A button with only an icon gets it when "Show toolbar button shapes" is on (MAC-54.2) |
| L196, the rim outside the dark box of 15 | one shadow layer, offset_x 0, offset_y 0.3, blur 1.3, spread 0, #00000066: differs by at most 2.7 of 255 in alpha from the six measured pixels (above 13 for 16, beside 25 for 22, below 40 for 41). With a spread of -0.3 (blur 1.6, #0000008c) 2.4: not worth the constant. The tolerance of 2 is for accents; this one is missed by 0.7 |

**Backlog 877.** The drawn accents are the tables of §3; run E adds nothing to the window's drawn grey (MAC-41.1).
**Backlog 1005** has nothing to fit.
**Backlog 5821.** The text selection under another accent is the second row of §2.1.

## 5. Every formula tried

Greatest difference over all accents, in brackets with the left-out accent; after a semicolon the same without graphite. "Shared
mix" is the constant the preset has already (0.025, 0.12 or 0.04). For a translucent part it is the difference as painted. For a
gradient the two end stops were fitted to the accent. The constants of each fit are in the output.

| macOS, scheme | part | reported | shared mix | mix | one line | line a channel |
|---|---|---|---|---|---|---|
| 15 light | slider_fill | 37 | 35 | 32 (34) | 25 (31) | 22 (40) |
| 15 light | slider_fill_pressed | 37 | 34 | 32 (34) | 25 (31) | 22 (40) |
| 15 light | progress_fill | 37 | - | 32 (35) | 26 (32) | 22 (41) |
| 15 light | menu_row_highlighted | 27 | - | 33 (33); 23 (25) | 29 (29); 18 (24) | 28 (31); 17 (31) |
| 15 dark | slider_fill | 115 | 112 | 86 (113); 37 (57) | 73 (112); 35 (57) | 71 (128); 31 (64) |
| 15 dark | slider_fill_pressed | 115 | 101 | 86 (113); 37 (57) | 73 (112); 35 (57) | 71 (128); 31 (64) |
| 15 dark | progress_fill | 115 | - | 86 (112); 39 (57) | 74 (111); 36 (57) | 72 (128); 32 (65) |
| 15 dark | menu_row_highlighted | 29 | - | 30 (43); 29 (43) | 31 (43); 26 (43) | 34 (47); 24 (47) |
| 26 light | default_button, progress_fill, toolbar_toggle_on, toolbar_image_on | 0 | - | 0 (0) | 0 (0) | 0 (0) |
| 26 light | default_button_pressed | 25 | - | 0 (0) | 0 (0) | 0 (1) |
| 26 light | checkbox_on, checkbox_mixed, radio_on, segment_selected | 6 | 1 | 1 (1) | 1 (1) | 0 (1) |
| 26 light | checkbox_on_pressed, checkbox_mixed_pressed, radio_on_pressed, segment_selected_pressed | 30 | 1 | 1 (1) | 1 (1) | 1 (2) |
| 26 light | checkbox_disabled_on, radio_disabled_on | 6 | 2 | 2 (2) | 2 (2) | 1 (2) |
| 26 light | switch_on | 8 | 2 | 1 (1) | 2 (2) | 1 (2) |
| 26 light | switch_on_pressed | 32 | 2 | 1 (1) | 2 (2) | 2 (3) |
| 26 light | switch_disabled_on | 8 | 4 | 3 (3) | 2 (2) | 2 (2) |
| 26 light | slider_fill | 6 | 1 | 1 (1) | 1 (2) | 1 (1) |
| 26 light | slider_fill_pressed | 30 | 1 | 1 (1) | 1 (2) | 1 (1) |
| 26 light | toolbar_toggle_on_pressed, toolbar_image_on_pressed | 25 | - | 20 (20) | 0 (0) | 0 (0) |
| 26 light | menu_row_highlighted | 27 | - | 34 (34); 23 (25) | 30 (30); 18 (24) | 29 (31); 17 (31) |
| 26 dark | default_button, progress_fill, toolbar_toggle_on, toolbar_image_on | 0 | - | 0 (0) | 0 (0) | 0 (0) |
| 26 dark | default_button_pressed | 25 | - | 0 (1) | 0 (1) | 0 (1) |
| 26 dark | checkbox_on, checkbox_mixed, radio_on, segment_selected | 7 | 1 | 1 (1) | 1 (1) | 1 (3) |
| 26 dark | checkbox_on_pressed, checkbox_mixed_pressed, radio_on_pressed, segment_selected_pressed | 31 | 1 | 1 (1) | 1 (1) | 1 (3) |
| 26 dark | checkbox_disabled_on, radio_disabled_on | 4 | 2 | 2 (2) | 1 (2) | 1 (2) |
| 26 dark | switch_on | 7 | 2 | 2 (2) | 1 (1) | 1 (3) |
| 26 dark | switch_on_pressed | 31 | 3 | 3 (3) | 2 (2) | 1 (2) |
| 26 dark | switch_disabled_on | 5 | 3 | 3 (3) | 2 (2) | 2 (2) |
| 26 dark | slider_fill | 6 | 2 | 1 (1) | 1 (1) | 1 (2) |
| 26 dark | slider_fill_pressed | 30 | 2 | 1 (2) | 1 (2) | 1 (2) |
| 26 dark | toolbar_toggle_on_pressed, toolbar_image_on_pressed | 35 | - | 22 (23) | 0 (0) | 0 (0) |
| 26 dark | menu_row_highlighted | 29 | - | 29 (43) | 30 (43); 26 (43) | 34 (47); 23 (47) |
| 27 light | default_button, progress_fill, toolbar_toggle_on, toolbar_image_on, menu_row_highlighted | 0 | - | 0 (0) | 0 (0) | 0 (0) |
| 27 light | default_button_pressed | 25 | - | 0 (0) | 0 (0) | 0 (1) |
| 27 light | checkbox_on, checkbox_mixed, radio_on, slider_fill, segment_selected | 6 | 1 | 1 (1) | 1 (1) | 1 (1) |
| 27 light | checkbox_on_pressed, checkbox_mixed_pressed, radio_on_pressed, slider_fill_pressed, segment_selected_pressed | 30 | 1 | 1 (1) | 1 (1) | 1 (2) |
| 27 light | switch_on | 8 | 2 | 2 (2) | 2 (2) | 2 (2) |
| 27 light | switch_on_pressed | 32 | 3 | 2 (2) | 2 (2) | 2 (3) |
| 27 light | switch_disabled_on | 11 | 4 | 2 (2) | 2 (2) | 2 (2) |
| 27 light | toolbar_toggle_on_pressed, toolbar_image_on_pressed | 20 | - | 16 (16) | 0 (0) | 0 (0) |
| 27 dark | default_button, progress_fill, toolbar_toggle_on, toolbar_image_on, menu_row_highlighted | 0 | - | 0 (0) | 0 (0) | 0 (0) |
| 27 dark | default_button_pressed | 25 | - | 0 (1) | 0 (1) | 0 (1) |
| 27 dark | checkbox_on, checkbox_mixed, radio_on, slider_fill, segment_selected | 6 | 1 | 0 (0) | 0 (0) | 0 (1) |
| 27 dark | checkbox_on_pressed, checkbox_mixed_pressed, radio_on_pressed, slider_fill_pressed, segment_selected_pressed | 30 | 1 | 1 (1) | 1 (1) | 1 (1) |
| 27 dark | switch_on | 6 | 3 | 3 (3) | 1 (1) | 1 (2) |
| 27 dark | switch_on_pressed | 30 | 3 | 3 (3) | 1 (1) | 1 (2) |
| 27 dark | switch_disabled_on | 8 | 3 | 4 (4) | 2 (2) | 2 (3) |
| 27 dark | toolbar_toggle_on_pressed, toolbar_image_on_pressed | 20 | - | 13 (13) | 0 (0) | 0 (0) |
| all light | selectedContentBackgroundColor | 30 | - | 13 (13) | 0 (0) | 0 (0) |
| all light | selectedTextBackgroundColor | 179 | - | 0 (1) | 0 (1) | 0 (1) |
| all light | keyboardFocusIndicatorColor | 82 | - | 90 (92); 11 (11) | 85 (91); 0 (1) | 85 (91); 0 (1) |
| all dark | selectedContentBackgroundColor | 46 | - | 17 (18) | 1 (1) | 0 (1) |
| all dark | selectedTextBackgroundColor | 116 | - | 63 (63) | 0 (1) | 0 (1) |
| all dark | keyboardFocusIndicatorColor | 29 | - | 21 (21) | 1 (2) | 1 (3) |
| 15 light | default_button, checkbox_on, checkbox_mixed, radio_on, popup_arrow_cell, first stop | - | - | 22 (24) | 22 (28) | 19 (29) |
| 15 light | default_button, checkbox_on, checkbox_mixed, radio_on, popup_arrow_cell, last stop | - | - | 36 (38) | 23 (26) | 21 (36) |
| 15 light | switch_on, first stop | - | - | 40 (43) | 22 (25) | 21 (37) |
| 15 light | switch_on, last stop | - | - | 22 (24) | 22 (28) | 19 (29) |
| 15 light | default_button_pressed, checkbox_on_pressed, checkbox_mixed_pressed, radio_on_pressed, first stop | - | - | 23 (27) | 23 (27) | 19 (28) |
| 15 light | default_button_pressed, checkbox_on_pressed, checkbox_mixed_pressed, radio_on_pressed, last stop | - | - | 34 (36) | 25 (30) | 25 (39) |
| 15 light | switch_on_pressed, first stop | - | - | 35 (36) | 25 (31) | 25 (41) |
| 15 light | switch_on_pressed, last stop | - | - | 24 (26) | 24 (29) | 19 (30) |
| 15 dark | default_button, popup_arrow_cell, first stop | - | - | 39 (58) | 35 (58) | 32 (65) |
| 15 dark | default_button, popup_arrow_cell, last stop | - | - | 32 (50) | 31 (50) | 27 (57) |
| 15 dark | checkbox_on, checkbox_mixed, radio_on, first stop | - | - | 39 (58) | 35 (57) | 31 (65) |
| 15 dark | checkbox_on, checkbox_mixed, radio_on, last stop | - | - | 32 (50) | 31 (50) | 27 (56) |
| 15 dark | switch_on, first stop | - | - | 32 (50) | 30 (50) | 27 (56) |
| 15 dark | switch_on, last stop | - | - | 38 (56) | 34 (56) | 31 (65) |
| 15 dark | default_button_pressed, checkbox_on_pressed, checkbox_mixed_pressed, radio_on_pressed, first stop | - | - | 45 (55) | 34 (65) | 34 (68) |
| 15 dark | default_button_pressed, checkbox_on_pressed, checkbox_mixed_pressed, radio_on_pressed, last stop | - | - | 35 (37) | 33 (58) | 32 (65) |
| 15 dark | switch_on_pressed, first stop | - | - | 34 (36) | 32 (57) | 31 (62) |
| 15 dark | switch_on_pressed, last stop | - | - | 46 (54) | 35 (66) | 35 (68) |

## 6. Open

- **The focus ring in light.** With graphite, no formula holds (82 and more): AppKit reports graphite's ring as an opaque
  #99999e. Without it, line s 1.062, o -26.5 at alpha 7f fits the seven others with 0 (left out 1). By the letter of
  specification §5 ("the fit has to give every measured accent within 2") this is a table and an accent of the user's own takes
  the reported colour; the formula with graphite as its one exception would give such an accent a better ring. Decided 2027-01-01: the
  formula, with graphite as its one exception. The table:

| model | graphite | red | orange | yellow | green | blue | purple | pink |
|---|---|---|---|---|---|---|---|---|
| `roles.focus_ring`, light | #99999e | #d321277f | #ec70027f | #f4b90e7f | #4eab307f | #0067f47f | #8426857f | #ec398d7f |

- **Not captured under the accents**, so nothing here says how they follow: a window that is not key, a hovered toolbar
  button, a pressed row of a source list (`sidebar_pressed`), the selected tab (`tab_selected`), macOS 12 to 14.
- The ring as painted differs from the reported NSColor by up to 4 (yellow, dark); §2.1 gives the reported one.
