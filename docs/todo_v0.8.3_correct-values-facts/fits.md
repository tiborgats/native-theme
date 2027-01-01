# Fits on captures (0.8.4, unit F5)

Values that no platform states as a number in the model's terms, fitted to captures of the platform itself. No new run was
made and nothing was fitted to a computed stand-in. Each script prints its result (`<script>.out` beside it) and the greatest
difference it leaves. The pieces of the captures the scripts read are in [fits/](fits/), cut by
[fits/cutouts.py](fits/cutouts.py), which names every capture. A difference is in steps of 255 unless a row says otherwise.
Scripts need numpy, scipy and Pillow.

## 1. macOS 26's continuous corner

**The formula.** For a corner of radius r in a box whose half sides are w and h, with coordinates from the box's corner along
the two edges, in units of r, and a(s) = min(1.52866, s / r) for the half side s along that edge, three cubics:

1. (0, a(h)), (0, 1.08849), (0, 0.86841), (0.07491, 0.63149)
2. (0.07491, 0.63149), (0.16906, 0.37282), (0.37282, 0.16906), (0.63149, 0.07491)
3. (0.63149, 0.07491), (0.86841, 0), (1.08849, 0), (a(w), 0)

The coefficients are those published for Apple's `UIBezierPath` rounded rectangle
([Drawing Code for iOS 7 Rounded Rectangles](https://www.paintcodeapp.com/blogpost/code-for-ios-7-rounded-rectangles)). What a
small box does is not as published there: the published code lowers the radius to s / 1.52866, macOS 26 keeps the radius
and only starts the curve at the middle of the side.

**In a pill**, where the middle of a side is nearer than 1.08849 r, the first and the last cubic would run on past the middle and
come back over it. `geometry::continuous_corner` cuts that part off, so the corner starts in the middle, but up to 0.0025 r inside
the edge, where its mirror image begins. With the cut the large push button still matches its capture within 1; with the control
held at the middle instead, its last rows differ by 3.

**Tried** (`fit_corner.py`): the circle; the superellipse with its exponent and extent free; the published path; the published path with
the radius lowered in a small box; the published path with only its start held to the box.

| fit | platform, part | value in the model's terms | script | greatest difference | used by |
|---|---|---|---|---|---|
| C1 | macOS 26, the curve (macos.md 2; MAC-RDS-2.1) | `CornerCurve::Continuous`: the formula above, r the part's corner radius | `fit_corner.py`, "one translucent fill" | **1** at every pixel of the eight controls read (push button and unchecked check box in four sizes, 2x), rounded to whole steps (1.5 before rounding). The fills are 20 and 25 of 255, so this proves the covered part to about 1/20 a pixel, not to 1/255 of it. Same pixels: circle 2.6 to 8.6; radius lowered 0.7 to 20; superellipse (n 2.67, extent 1.27 r) 1.3 where the box has room, and no rule for a small one | M1 (helper), P1, E1, I1 |
| C2 | macOS 26, radii of controls | push button, pop-up and pull-down 4, 5, 6, 14 (mini, small, regular, large; 14 is half the height); check box 3.5, 4.5, 5.5, 6.5 | the same, radius free | 0.04 of a point from these | M1 |
| C3 | macOS 26, checked check box (an opaque fill) | the same curve and radii | the same, "opaque" | 2.8 to 8.3. AppKit paints the edge more than once, which makes it denser than one fill; a second pass of alpha 0.8 was fitted beside the curve. Not separable further | M1 |
| C4 | macOS 26, `window.frame` corners (F2W-6; macos.md 49) | radius **16** plain, 20 compact, 26 unified, the same curve | the same, "window" | 12, 12 and 18 with the window server's own soft edge, 1 - (1 - covered)^(1/2.2), where the radius left free gives 16.02, 20.06 and 26.11. Drawn with an ordinary edge, as our renderers do: 77, 84 and 80 at these radii, 42, 52 and 61 at 16.8, 20.8 and 26.9, the radii nearest to the capture then. Circle, ordinary edge, its best radius (16.9, 21.0, 27.1): 96, 116, 142. **Not within 1/255**: the window's edge is not the covered part | M1 |
| C5 | macOS 26, alert and sheet | radius 26 | the same, "glass panels" | fitted 26.4 and 26.2; rms 0.02 of the covered part (circle 0.05). Estimated from what shows through the glass, so no greatest difference in colour is given | M1 |
| C6 | macOS 26, `menu.panel` | radius 12 | the same | fitted 12.2; rms 0.01 (circle 0.02) | M1 |
| C7 | macOS 26, `popover.panel` | radius about 21, not settled to half a point | the same | fitted 21.2; rms 0.03 (circle 0.05); the panel's edge lies on a half pixel | M1 |

## 2. Shadows

Layers as the model has them: the part's box grown by the spread, moved down, blurred with sigma = blur / 2, sides 0 throughout.
"Greatest" is the greatest difference in steps of 255 of the shadow's alpha over every pixel outside the part, then the root
mean square, then the strongest alpha there, which says what share the difference is. The layers fitted without rounding are
in `fit_shadows_desktops.out`; the differences here are those of the values stated.

Two limits of the captures. macOS 15 draws its shadow with noise: the left and the right half of one window differ by up to 5
steps, so about 4 is what any formula leaves there (macOS 26: 2). macOS draws a panel's outline as a line of one pixel,
which is the first layer of each macOS row; its alpha is read on the straight sides. In dark macOS 26 the second pixel is a little
darker too, which is where the window, alert, sheet and menu rows have their greatest difference.

| fit | platform, part | value in the model's terms | script | greatest difference | used by |
|---|---|---|---|---|---|
| S1 | GNOME, window (GN-64; gnome.md 3.9) | as the render nodes state them, nothing fitted: active #00000026 blur 14 spread 5, #0000001a blur 5 spread 2, #0000000d spread 1; inactive #00000014 blur 10 spread 5, #0000000d spread 1; high contrast active: the spread-1 layer at 80 % | `fit_shadows_desktops.py`, `gnome-window-*` | active 5.6 (rms 0.6) of 56; inactive 2.4 (rms 0.3) of 29; high contrast 13.2 (rms 0.6) of 213. Greatest at the corners in each, where the picture is not the Gaussian of the same numbers; along the straight sides at most 1 | K4 |
| S2 | GNOME, dialog and sheet (GN-56) | as stated: #00000608 blur 14 spread 2, #0000061a blur 5 spread 2, #0000000d spread 1 | `fit_shadows_desktops.py`, `gnome-dialog` | 5.3 (rms 0.3) of 34, at a corner | K4 |
| S3 | GNOME, menu and popover | as stated: #0000000d spread 1, #00000017 blur 5 down 1 spread 1, #0000000d blur 14 down 2 spread 3 | `fit_shadows_desktops.py`, `gnome-menu` | 4.0 (rms 0.4) of 37, at a corner | K4 |
| S4 | GNOME, card, and the selected toggle, whose nodes are the same | as stated: #00000608 spread 1, #00000612 blur 3 down 1 spread 1, #00000608 blur 6 down 2 spread 2 (the toggle has the last two alone) | `fit_shadows_desktops.py`, `gnome-card` | 3.4 (rms 0.2) of 29, at a corner | K4 |
| S5 | Windows, tooltip | one layer: blur 6, spread -0.6, down 3.8; black at 0.13 light, 0.24 dark | `fit_shadows_desktops.py`, `windows-*-tooltip` | light 1.8 (rms 0.2) of 24; dark 3.0 (rms 0.3) of 45 | K4 |
| S6 | Windows, menu and drop-down list | one layer: blur 12, spread -1.8, down 8.7; black at 0.14 light, 0.27 dark | `fit_shadows_desktops.py`, `windows-*-menu`, `-list` | menu: light 1.6 (rms 0.2) of 31; dark 3.2 (rms 0.3) of 58. List: light 2.2 (rms 0.2) of 31; dark 4.8 (rms 0.5) of 58 | K4 |
| S7 | Windows, flyout | one layer: blur 11.4, spread -1.1, down 7.8; black at 0.14 light, 0.26 dark | `fit_shadows_desktops.py`, `windows-*-flyout` | light 1.3 (rms 0.1) of 31; dark 2.2 (rms 0.2) of 58 | K4 |
| S8 | Windows, dialog | two layers. Light: black at 0.093, blur 12, spread 1.8, down 3; 0.13, blur 39, spread -1.4, down 37. Dark: 0.22, blur 12, spread 2, down 2.3; 0.27, blur 38, spread -1.4, down 36 | `fit_shadows_desktops.py`, `windows-*-dialog` | light 6.3 (rms 1.4) of 52; dark 10.2 (rms 2.5) of 102. **Not within 1/255**: one layer leaves 11.0 and 22.7, three 4.7 and 8.2, with layers that differ between light and dark, so two are stated. The capture ends 48 px round the panel; the shadow goes on below it | K4 |
| S9 | macOS 15, window in front and alert | two layers: the line, black at 0.13 light, 0.94 dark, blur 0, spread 1; black at **0.4** light, **0.7** dark, blur **40**, down **18** | `fit_shadows_desktops.py`, `macos15-*-window-key`, `-alert` | window: light 4.4 (rms 0.8) of 84; dark 3.8 (rms 0.9) of 144. Alert: light 5.0 (rms 1.2) of 85; dark 3.9 (rms 1.3) of 144 | K4 |
| S10 | macOS 15, window not in front | the line 0.12 light, 0.85 dark; black at **0.25** light, **0.45** dark, blur **24**, down **8** | `fit_shadows_desktops.py`, `macos15-*-window-not-key` | light 4.5 (rms 0.6) of 48; dark 3.7 (rms 0.6) of 83 | K4 |
| S11 | macOS 15, sheet | the line as the window's in front; black at **0.26** light, **0.46** dark, blur **40**, down **18** | `fit_shadows_desktops.py`, `macos15-*-sheet` | light 5.8 (rms 1.7) of 55; dark 6.3 (rms 1.7) of 95 | K4 |
| S12 | macOS 15, menu | the line 0.12 light, 0.84 dark; black at **0.25** light, **0.31** dark, blur **16**, down **4** | `fit_shadows_desktops.py`, `macos15-*-menu` | light 4.0 (rms 0.8) of 42; dark 4.5 (rms 0.8) of 49 | K4 |
| S13 | macOS 15, popover | the line 0.12 light, 0.85 dark; black at **0.25** light, **0.3** dark, blur **16**, down **4** | `fit_shadows_desktops.py`, `macos15-*-popover` | light 4.7 (rms 0.6) of 31; dark 3.6 (rms 0.6) of 36. Read on the side away from the arrow | K4 |
| S14 | macOS 15, tooltip (Reduce Transparency off) | the line 0.08 light, 0.45 dark; black at **0.2** light, **0.25** dark, blur **8**, down **2** | `fit_shadows_desktops.py`, `macos15-*-tooltip` | light 3.6 (rms 0.6) of 31; dark 3.8 (rms 0.6) of 37 | K4 |
| S15 | macOS 26, window in front and alert | two layers: the line, black at 0.15 light, 0.93 dark, blur 0, spread 1; black at **0.4** light, **0.7** dark, blur **40**, down **18** | `fit_shadows_desktops.py`, `macos26-*-window-key`, `-alert` | window: light 2.1 (rms 0.4) of 82; dark 5.6 (rms 0.6) of 146. Alert: light 2.2 (rms 0.6) of 82; dark 6.8 (rms 1.0) of 147 | K4 |
| S16 | macOS 26, window not in front | the line 0.14 light, 0.83 dark; black at **0.25** light, **0.45** dark, blur **24**, down **8** | `fit_shadows_desktops.py`, `macos26-*-window-not-key` | light 1.8 (rms 0.3) of 46; dark 5.5 (rms 0.4) of 85 | K4 |
| S17 | macOS 26, sheet | the line as the window's in front; black at **0.26** light, **0.46** dark, blur **40**, down **18** | `fit_shadows_desktops.py`, `macos26-*-sheet` | light 4.1 (rms 1.3) of 53; dark 7.9 (rms 1.4) of 98 | K4 |
| S18 | macOS 26, menu | the line 0.14 light, 0.83 dark; black at **0.25** light, **0.31** dark, blur **16**, down **4** | `fit_shadows_desktops.py`, `macos26-*-menu` | light 1.5 (rms 0.3) of 41; dark 3.6 (rms 0.4) of 52 | K4 |
| S19 | macOS 26, popover | the line 0.27 light, 0.85 dark; black at **0.25** light, **0.3** dark, blur **16**, down **4** | `fit_shadows_desktops.py`, `macos26-*-popover` | light 1.4 (rms 0.3) of 28; dark 1.6 (rms 0.3) of 33. Read on the side away from the arrow | K4 |
| S20 | macOS 26, tooltip (Reduce Transparency off) | the line 0.18 light, 0.45 dark; black at **0.2** light, **0.25** dark, blur **8**, down **2** | `fit_shadows_desktops.py`, `macos26-*-tooltip` | light 0.7 (rms 0.2) of 28; dark 0.8 (rms 0.2) of 35 | K4 |
| S21 | macOS 15, push button and pop-up button (macos.md 25 to 27) | two layers. Light: black at 0.96, blur 2.95, spread -2.44, down -0.56; black, blur 2.15, spread -3.16, down 2.8. Dark: black, blur 2.54, spread -2.48, down -0.86; black, blur 2.08, spread -2.56, down 1.94 | `fit_shadows_desktops.py`, `macos15-*-push` | light 7.4 (rms 1.4) of 62; dark 5.2 (rms 1.0) of 41. The shadow's corner is rounder than the button's (a shape of radius 6 leaves 3.8 and 4.0), which the negative spreads stand in for. Values to the second digit: a tenth moves the edge by 2 to 5 | K4 |
| S22 | macOS 15, dark check box | two layers: black at 0.26, blur 0.88, spread 0.16, down 0.05; 0.1, blur 0.77, spread 0.04, down 1.04 | `fit_shadows_desktops.py`, `macos15-dark-checkbox-off` | 1.0 (rms 0.2) of 41. The light check box has none | K4 |
| S23 | macOS 15, light selected segment | two layers: black at 0.15, blur 0, spread 1; black, blur 2.05, spread -1.46, down 1.04 | `fit_shadows_desktops.py`, `macos15-light-segment` | 3.1 (rms 0.5) of 80. The dark segment has a light line round it, not a shadow alone; not fitted | K4 |

Not fitted: the toast's shadow of GNOME (its nodes were not read), GNOME's slider and switch thumbs (their nodes state them:
gnome.md 3.13, 3.21), and macOS 26's controls (not looked at for a shadow here).

## 3. Marks

Points in the mark's square of one by one, whose side is given; the stroke's width in logical pixels. The greatest difference
is in steps of 255 of the covered part of a pixel, over the pixels of the square, for the values as stated here. Pictures, not
the platforms' artwork files, were read. GNOME, Windows and macOS 15 are read at scale 1 (GNOME's captures at scale 2 are the
same pictures, and macOS 15's are its scale-1 artwork enlarged), macOS 26 at scale 2, the two glyphs of Windows' menu at both.

**What the mitre costs.** Every platform here draws a line's corners round, where it draws round ends, and so does a mark that is
`round` in the model (`MarkShape::Lines`); one that is not has square ends and mitred corners. The column "greatest difference" is
for mitred corners, the column "with round corners" for the same fit with round ones: that takes most of the difference away in
GNOME and in macOS 26. The presets state the points of the second column for a mark that is `round`.

| fit | platform, part | value in the model's terms | script | greatest difference | with round corners | used by |
|---|---|---|---|---|---|---|
| M1 | GNOME, check mark (GN-17, GN-41), in the check box and in a menu | `marks.check`: `Lines` (0.25, 0.503), (0.451, 0.693), (0.752, 0.301), round ends; square = the box of 20; stroke 2 | `fit_marks.py`, `gnome-check`, `gnome-menu-check` | 22.6 (rms 4.3), all of it at the corner | (0.25, 0.501), (0.451, 0.699), (0.75, 0.301): 6.2 (rms 1.1) | K2, and the platform's preset |
| M2 | GNOME, mixed mark | `marks.mixed`: `Boxes` [0.201, 0.4, 0.597, 0.2], corner radius 0.1 (half the height); the same square | `fit_marks.py`, `gnome-mixed` | 3.8 (rms 0.6) | - | K2, and the platform's preset |
| M3 | GNOME, arrow of an `AdwExpanderRow`, a stroked one of 12 x 7 (GN-18) | `marks.arrow`: `Lines` (0.187, 0.377), (0.5, 0.682), (0.813, 0.377), round ends; square 16; stroke 2 | `fit_marks.py`, `gnome-row-arrow` | 12.4 (rms 2.0), at the corner | (0.188, 0.376), (0.5, 0.687), (0.811, 0.376): 4.8 (rms 0.6) | K2, and the platform's preset |
| M4 | GNOME, arrow of `GtkExpander`, narrower at the same stroke; a drop-down's is the same path, 10.2 x 6.2 (GN-18), so `combo_box.chevron_shape` | (0.25, 0.377), (0.5, 0.62), (0.751, 0.377), round ends; square 16; stroke 2 | `fit_marks.py`, `gnome-arrow` | 13.0 (rms 1.9), at the corner | (0.251, 0.376), (0.5, 0.625), (0.749, 0.376): 3.1 (rms 0.5) | K2, and the platform's preset |
| M5 | Windows, check mark of the check box (the glyph at 12, W-7) | `marks.check`: `Lines` (0.118, 0.559), (0.376, 0.8), (0.886, 0.301), round ends; square 12 in the middle of the box of 20; stroke 1.23 | `fit_marks.py`, `windows-check` | 22.2 (rms 3.5), at the corner | (0.12, 0.557), (0.376, 0.803), (0.885, 0.3): 12.5 (rms 2.1) | K2, and the platform's preset |
| M6 | Windows, check mark of a menu item (E73E at 12, W-4), another glyph: thinner and smaller | `menu.check_shape`: `Lines` (0.155, 0.53), (0.375, 0.75), (0.845, 0.28), round ends and corners; square 12; stroke 0.85 at scale 1, 0.77 at scale 2 | `fit_marks.py`, `windows-menu-check`, `-200`, `-dark`, `-contrast` | 11.1 (rms 1.0) at scale 2; 6.4 (rms 0.9) at scale 1 | the values stated, at scale 2: 4.6 (rms 0.4); scale 1's own, within 0.005 of them: 4.5. The brush is the secondary text brush, #9e000000 light and #c5ffffff dark: at scale 2 the glyph covers pixels wholly and they are 95, where #cc000000 would give 50 (W-121). Light ink on a dark ground is drawn heavier, as DirectWrite does at gamma 1.8 (W-42): the dark and the contrast picture give the same points and 1.11. With that correction taken out (computed once, not in the script) light, dark and contrast give 0.88 to 0.90 at scale 1 | K2, and the platform's preset |
| M7 | Windows, mixed mark | `marks.mixed`: `Boxes` [0.156, 0.448, 0.692, 0.104], corner radius 0.052 (half the height); square 12 | `fit_marks.py`, `windows-mixed` | 5.3 (rms 0.5) | - | K2, and the platform's preset |
| M8 | Windows, arrow of a drop-down field and of an expander (E70D at 12) | `marks.arrow`: `Lines` (0.218, 0.366), (0.5, 0.642), (0.782, 0.366), square ends; square 12; stroke 1 | `fit_marks.py`, `windows-field-arrow`, `windows-expander-arrow` | field 7.2 (rms 1.3), stroke 0.96. The expander draws the same glyph on other pixels: (0.227, 0.369), (0.507, 0.636), (0.786, 0.369), stroke 1, leaves 20.1 (rms 2.6), at the corner | (0.213, 0.359), (0.5, 0.644), (0.787, 0.359), round ends: 4.5; expander 15.3 | K2, and the platform's preset |
| M9 | macOS 15, check mark | `marks.check`: `Lines` (0.233, 0.56), (0.429, 0.787), (0.76, 0.291), round ends; square = the box of 14; stroke 2 | `fit_marks.py`, `macos15-check` | 20.9 (rms 6.0) | 18.6 | K2, and the platform's preset |
| M10 | macOS 15, mixed mark (MAC-RDS-3) | `marks.mixed`: `Boxes` [0.157, 0.411, 0.695, 0.179], corner radius 0.089; the same square | `fit_marks.py`, `macos15-mixed` | 12.8 (rms 2.3). The artwork is 2.5 high with soft edges, not 2 with sharp ones | - | K2, and the platform's preset |
| M11 | macOS 15 and 26, disclosure triangle (the two systems' pictures are the same bytes) | `expander.arrow`, pointing right: (0.452, 0.232), (0.709, 0.492), (0.45, 0.741), round ends; square 13; stroke 1.44 | `fit_marks.py`, `macos15-disclosure` | 15.8 (rms 3.5) | 14.5 | K2, and the platform's preset |
| M12 | macOS 26, check mark | `marks.check`: `Lines` (0.245, 0.548), (0.431, 0.742), (0.741, 0.295), round ends; square = the box of 16; stroke 2 | `fit_marks.py`, `macos26-check` | **95.8** (rms 10.4), at the corner | (0.25, 0.545), (0.432, 0.755), (0.736, 0.293): 33.6 (rms 3.5) | K2, and the platform's preset |
| M13 | macOS 26, mixed mark (MAC-10.1) | `marks.mixed`: `Boxes` [0.298, 0.438, 0.404, 0.125], corner radius 0.062 (half the height); the same square | `fit_marks.py`, `macos26-mixed` | 7.8 (rms 1.0). 6.5 wide, where the row reads 6 | - | K2, and the platform's preset |
| M14 | macOS 26, arrow of a combo box | `marks.arrow`: (0.316, 0.412), (0.5, 0.588), (0.684, 0.412), round ends; square 16; stroke 1.5. In the field it stands 0.82 left of the middle of its 25 x 19 area and 0.25 below it (the points as read: (0.265, 0.427), (0.449, 0.604), (0.633, 0.427)) | `fit_marks.py`, `macos26-combo-arrow` | 46.8 (rms 6.2), at the corner, for the points as read | (0.266, 0.425), (0.449, 0.61), (0.631, 0.425): 10.2 (rms 1.4) | K2, and the platform's preset |
| M15 | macOS 15, double chevron of the pop-up button (macos.md 112) | `combo_box.chevron_shape`: `Lines` (0.327, 0.379), (0.501, 0.202), (0.676, 0.379) and (0.327, 0.624), (0.501, 0.802), (0.676, 0.624), square ends; square = the blue area of 16; stroke 1.48 | `fit_marks.py`, `macos15-popup` | 24.6 (rms 7.9) | 22.9 | K2, and the platform's preset |
| M16 | macOS 26, double chevron of the pop-up button | (0.297, 0.44), (0.478, 0.272), (0.659, 0.44) and (0.297, 0.657), (0.478, 0.824), (0.659, 0.657), round ends; square of 16 in the middle of the button's height; stroke 1.44. The pair stands 0.77 below that middle | `fit_marks.py`, `macos26-popup` | 32.6 (rms 4.4), at the corners | (0.298, 0.441), (0.478, 0.268), (0.658, 0.441) and (0.298, 0.656), (0.478, 0.828), (0.658, 0.656): 12.0 (rms 1.5) | K2, and the platform's preset |
| M17 | macOS 14, 15 and 26, spinner (macos.md 19, 79; the three systems' pictures are alike) | `spinner.spokes`: 8 spokes, `length` **0.308**, `width` **0.126** of the diameter (32 at the regular size: 9.8 and 4.0), round ends; `opacities` clockwise from the top, as alpha of black (light) and white (dark): **0.29, 0.03, 0.07, 0.1, 0.15, 0.16, 0.22, 0.24** | `fit_marks.py`, `macos*-spokes-*` | the opacities are read at each spoke's middle (74, 8, 18, 25, 37, 42, 56, 61 of 255) and are close to eighths of the strongest. The shape leaves 42 of 82 at one pixel of a spoke's round end (rms 2.7): the artwork's edge is soft | - | K2, M1 |
| M18 | Windows, arrow of a submenu (E974 at 12, W-3), turned to point down as `marks.arrow` does | `menu.submenu_arrow_shape`: `Lines` (0.207, 0.374), (0.5, 0.667), (0.793, 0.374), round ends and corners; square 12, whose middle across the arrow is taken to be the arrow's own; stroke 0.87 at scale 1, 0.97 at scale 2 | `fit_marks.py`, `windows-submenu-arrow`, `-200` | 11.9 (rms 1.4) at scale 2; 2.9 (rms 0.7) at scale 1 | the values stated, at scale 2: 5.7 (rms 0.6); scale 1's own, within 0.004 of them: 2.9 | stated by windows-11; the next Windows run reads the glyph's outline |

Not fitted: the submenu arrow of macOS, which is another shape than its `marks.arrow`. GNOME's is the row's arrow turned (the same
pixel values). The arrow of macOS 15's combo box was fitted later: MAC-60.50.

## 4. The springs of two dialogs

The differences are in the scale the dialog is drawn at, and in pixels of its width. `dialog.entrance_scale` is the scale it
starts from.

| fit | platform, part | value in the model's terms | script | greatest difference | used by |
|---|---|---|---|---|---|
| T1 | GNOME, dialog coming in (GN-84.4) | `entrance_scale` **0.8**; `CubicBezier(0.33, 0.71, 0.27, 1.305)` over **266 ms**. The opacity runs on the same curve from 0 to 1 (its seven samples differ from the scale's progress by 0.0018 at most), held at 1 where the curve passes it | `fit_springs.py`, "GNOME" | 0.003 of the scale, 1.1 px of 360 (rms 0.0014), against 20 samples. The curve's start is 26 ms after the call, the platform's 17 ms; the platform is within 0.0006 of rest from 317 ms on. Left free, the start scale comes out 0.738 with the same difference, so 0.8 comes from the spring (T2), not from the curve | K5, P1, E1, I1, the GNOME preset |
| T2 | the same, as the model's `Timing::Spring` | mass 1, stiffness **505**, damping **28**, from scale 0.8, `duration_ms` 333 (from its start at 17 ms to the first plain frame at 350 ms) | the same, "Spring" | **0.0011** of the scale, 0.4 px (rms 0.0004), no free start: left free, the start scale is 0.799. It is the better of the two, and the model has it already | the same |
| T3 | macOS 26, sheet coming in (MAC-28.3, MAC-37.2). **MAC-60.36 to 60.38 beat this row**: 0.900 on 15, 26 and 27, a curve of its own for the scale and one for the fade | `entrance_scale` 0.84 (the button's first width, 0.839 in one recording, 0.891 in the other); **no curve: the duration alone, 217 ms** (from the button's first frame to the sheet at rest: 217 ms light, 216 ms dark, run 52059484392) | the same, "macOS 26" | Not settled. One recording alone is met to 0.2 to 1.0 px of 261 by a curve of its own, but the four curves are not one: x1 stands at its bound of 1 in two, and the scale at the first sample had to be left free. One curve for all four leaves 3.3 px and wants its start 150 to 200 ms before the first sample; held to 50 ms (the button shows 33), 6.4 px. A spring leaves 2.6 to 4.6 px alone and 6.2 px for all | K5, the macOS preset |

T3 was settled, as far as the recordings go, by 12 recordings of four runs: MAC-60.36 to 60.38.
