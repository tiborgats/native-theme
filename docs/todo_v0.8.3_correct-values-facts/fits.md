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
