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
gnome.md 3.13, 3.21), and macOS 26's controls (not looked at for a
shadow here).
