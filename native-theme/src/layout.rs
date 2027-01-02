//! Layout: the global gaps and default geometry, and the layout conventions
//! of a platform.

use std::sync::Arc;

/// The global layout metrics of a resolved theme.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct LayoutMetrics {
    /// The gap between adjacent widgets, in logical pixels; `None` where
    /// neither the platform nor the preset states it (same for the other three
    /// layout gaps).
    pub widget_gap: Option<f32>,
    /// The margin inside a container, in logical pixels.
    pub container_margin: Option<f32>,
    /// The margin inside a window, in logical pixels.
    pub window_margin: Option<f32>,
    /// The gap between sections, in logical pixels.
    pub section_gap: Option<f32>,
    /// The default corner radius in logical pixels, for toolkit-wide theme
    /// structs.
    pub corner_radius: f32,
    /// The default large corner radius, in logical pixels.
    pub corner_radius_lg: f32,
    /// The default border width, in logical pixels.
    pub border_width: f32,
    /// The default border opacity (`0.0..=1.0`).
    pub border_opacity: f32,
    /// Whether shadows are drawn by default.
    pub shadow_enabled: bool,
    /// Whether a scrolled area's content fades out at an edge it can scroll
    /// past; `None` where no source states it.
    pub scroll_edge_fade: Option<bool>,
    /// Whether an inner scrolled area at its end hands the wheel on to the
    /// area around it; `None` where no source states it.
    pub scroll_chaining: Option<bool>,
    /// Whether content can be pulled past its end and springs back; `None`
    /// where no source states it.
    pub overscroll: Option<bool>,
    /// The pointer cursor's size, in logical pixels.
    pub cursor_size_px: Option<f32>,
    /// The pointer cursor theme.
    pub cursor_theme: Option<Arc<str>>,
    /// How a popup's position (a menu's, a combo box's list) is turned into
    /// device pixels; `None` where no source states it.
    pub popup_placement: Option<PopupPlacement>,
    /// How a press outside an open context menu closes it; `None` where no
    /// source states it.
    pub context_menu_dismissal: Option<ContextMenuDismissal>,
    /// How a dialog drawn in its window's overlay (not a window of its own)
    /// is centred on whole pixels; `None` where no source states it.
    pub overlay_dialog_placement: Option<OverlayDialogPlacement>,
    /// How the toolkit's painter lays a part's fill and its lines on device
    /// pixels, its rasteriser and its pen at every scale, and below scale 1
    /// a text's row; `None` where no
    /// source states it (the toolkit's own). A connector paints by its rule
    /// where it is stated, whatever the scale or a stroke's width, and not
    /// where it is `None`.
    pub raster_rule: Option<RasterRule>,
}

/// How the toolkit's painter lays a part's fill and its lines, and below
/// scale 1 its text's row, on device pixels ([`LayoutMetrics::raster_rule`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum RasterRule {
    /// Qt 6's raster paint engine, as Breeze paints with it (Qt 6.12.1,
    /// offscreen; `s` the scale, `c` a pen's centre in logical pixels):
    ///
    /// * **A part's brush and pen**, one path drawn with both: the brush
    ///   fills the path to the pen's centre line by its area's coverage
    ///   ([`qt_fill_path`](crate::qt_fill_path)), the pen strokes the path
    ///   ([`qt_pen_path`](crate::qt_pen_path)), the thin drawer where its
    ///   width times `s` is at most 1 and the wide pen's outline above
    ///   (kde-more.md K215: the fill to the centre line 0 steps of 255 from
    ///   Breeze's own call in 73 cases measured, light and dark, at scales 1
    ///   and 2, and three parts by source alone; K448: the scroll bar's
    ///   thumb, a pen of 1.001, the fill to the centre line, 22 of 22 rows
    ///   within 2 steps at 2 to 0.2, light and dark).
    /// * **An aliased rectangle's fill** (`fillRect`, an aliased `drawRect`'s
    ///   brush) covers the device columns `floor(l + 0.5)` to `floor(r −
    ///   0.5)` of its device edges `l = s × x + dx` and `r = fma(s, w, l)`,
    ///   and its pens the columns `floor(l)` and `floor(r)`; on each axis
    ///   alike, so each device row goes to the rectangle holding its centre,
    ///   and a centre on an edge to the upper one (K386: every untied column
    ///   of P18 and P21a, and 1 227 of 1 273 and 711 of 714 columns decided
    ///   by a tie, the misses within one ulp of a tie; K508: a table's rows,
    ///   10 of 10 edges at 0.75 and 0.6). A view scrolled by `v` pixels
    ///   keeps the rule: a row whose top lies at `B` (its top less `v`) fills
    ///   from device row `r(s × B)`, `r(v)` = `floor(v + 0.5)` (kde-more.md
    ///   K1088: a table and a list, grid off, v 0 to 12, 65 of 65 at 0.9 to
    ///   0.5; a list's selected row, its highlight inset 1, from
    ///   `r(s × (B + 1))` to `r(s × (B' − 1)) − 1`, `B'` the next row's top).
    ///   With a table's grid the line before each row is on `floor(s × (B −
    ///   1/2))` and the row's fill starts on the device row after it (K1089,
    ///   K720's rule, 65 of 65 at each scale).
    /// * **Marks stroked by Qt's pen** ([`MarkShape`](crate::MarkShape)'s
    ///   lines): square ends and a mitre join cut at twice the pen's width,
    ///   the mitre limit 2, `QPen`'s default
    ///   ([`QtPenJoin::Miter`](crate::QtPenJoin::Miter) of 2,
    ///   [`qt_wide_pen_path`](crate::qt_wide_pen_path); K36: the check
    ///   mark, square ends, mitred; K42: Breeze's arrows, square ends and a
    ///   mitred corner; K160). Breeze's check mark and arrow meet at right
    ///   angles, a mitre of `1 / sin 45°` ≈ 1.41 widths, which the limit does
    ///   not cut.
    /// * **Below scale 1, the thin pen.** An aliased pen of one logical pixel
    ///   lays one device pixel on `floor(s × c)`, at `s` of its alpha (K389:
    ///   within 0.3 to 1.5 steps at every offset, at 0.9 to 0.2; the tab's
    ///   underline K252 and K164, its row 32 of 32 at 0.9 to 0.3 and 28 of 28
    ///   at 0.2, its alpha within 3 steps 32 of 32 at 0.9 to 0.5 but 28 of 32
    ///   at 0.4 and 0.3 and 24 of 28 at 0.2, the misses at 13.5 and 14 pt 4 to
    ///   8 steps darker, K393, K396; its ends `floor(s × L)` to `floor(s ×
    ///   R)`, `L` its first column and `R` its last column + 1 at scale 1,
    ///   K394, but where its box reaches the tab's right edge right to left
    ///   one column short, 4 of K341's 40; the slider's tick marks, 96 of 96
    ///   at 0.9 to 0.4, K395; the tool bar's separator K239, both directions
    ///   at 0.9 to 0.2, K397; the expander's focus line and the table's grid
    ///   K152, K398; the tree header's lines at 0.5, K404). An antialiased pen
    ///   of one logical pixel is a box one device pixel wide at `s` of its
    ///   alpha centred on `s × c`, each device pixel taking the box's share of
    ///   it (K388: within 1.0 to 1.8 steps at 0.9 to 0.2, 16 offsets each); a
    ///   frame's pen lies half a pixel inside its edge (K390).
    /// * **Below scale 1, inside the widget.** Every part's fill and pen are
    ///   drawn only inside its widget's device span, `r(s × x)` to
    ///   `r(s × (x + w)) − 1` for a widget at `x`, `w` wide, `r(v)` being
    ///   `floor(v + 0.5)` (K409: 894 of 896, exact halves up in 252 of 254;
    ///   K413: every drawn row of a combo box inside it), so a line on a
    ///   device row outside it is not drawn (K416, K417, K718). At 0.7, where
    ///   `0.7 × (x + w)` is a decimal half, the far edge is not stated: of
    ///   seven such readings K409's x 12, w 13 ends a row short, while its
    ///   five others (x 13, w 12, the same sum, among them) and K718's
    ///   y 53, h 22 do not, so no rule of `x + w` fits, and the fused
    ///   `fma(0.7, w, 0.7 × x)` in `f64`, which fits K409's six, misses
    ///   K718's.
    /// * **Below scale 1, a text's row.** A control keeps its font's logical
    ///   metrics and its own logical height at every scale (K1068: the font's
    ///   height 18, ascent 14; the controls' 22, 22, 32 and 18). Its text's
    ///   baseline lies on the device row `r(s × Lb)`, `Lb` the logical
    ///   baseline: the control's top plus its contents' top, plus (the
    ///   contents' height − the font's height) / 2, plus the ascent (K1068:
    ///   a check box and a radio button, contents 0 and 22, and a label,
    ///   contents 0 and 18, at window y 50 to 53, 112 of 112 each, light and
    ///   dark, at 1, 0.9, 0.8, 0.75, 0.7, 0.6 and 0.5). A line edit's exact
    ///   halves go down: `ceil(s × Lb − 1/2)` (K1068: contents 6 and 20, 112
    ///   of 112). Not measured: other faces and sizes, other controls, an odd
    ///   spare height (every one read left an even one); not settled: why
    ///   the line edit's halves go down.
    /// * **At scale 1 and above**, an aliased pen of one logical pixel on the
    ///   logical row `Y`, from column `x0` to column `x1`, covers the device
    ///   pixels whose centre lies inside the half-open box `(s (x0 − 1/2),
    ///   s (x1 + 1/2)] × (s (Y − 1/2), s (Y + 1/2)]`, square ends, no
    ///   antialiasing: at scale 1 the row `Y` and the columns `x0` to `x1`
    ///   alone (K252: the tab's underline, 128 of 128 at 1, 1.25, 1.5 and 2,
    ///   light and dark, at 10 pt tab 0's row 26, columns 114 to 141 at 1;
    ///   K164: device rows 51 and 52, columns 227 to 282 at 2).
    /// * **An over-long radius** is cut to half the box's side on that axis
    ///   alone, as `drawRoundedRect` cuts it ([`CornerRadius`](crate::CornerRadius)).
    ///
    /// Not measured: scales between those read, a pen of another width than
    /// 1 and 1.001, and a stroke of Qt Quick's.
    QtRaster,
}

/// How a dialog centred in its window's overlay is put on whole pixels,
/// where the spare room is odd or the scale fractional.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum OverlayDialogPlacement {
    /// Kirigami's `Dialog`, in logical pixels on each axis, `r(v)` being
    /// `floor(v + 0.5)` (kde-more.md K412, 48 of 48 readings each: windows
    /// asked 799 x 599, 800 x 600 and 801 x 601, the dialog with and without
    /// its close button, at scales 2, 1, 0.9, 0.8, 0.75, 0.7, 0.6 and 0.5,
    /// light; K334: the place also at 1.25 and 1.5, and in dark at 1 and 2):
    ///
    /// - The overlay, the dialog's parent, is the window's logical size as
    ///   the window holds it, `L' = r(r(s × L) / s)` for a window asked `L`
    ///   at scale `s` (K408's rule for a window; a window asked 801 is 802
    ///   at 0.6 and 0.5, one asked 799 is 798 at 0.6 and 800 at 0.5).
    /// - The dialog of size `d` stands at `x = r((L' − d) / 2)` in that
    ///   overlay: a whole logical pixel, the half rounded up (towards larger
    ///   x and y), never on the half (K269 (3): 304.5 → 305, 303.5 → 304,
    ///   240.5 → 241).
    /// - Its panel's fill begins at the device column `ceil(s × (x + 1))`
    ///   and row `ceil(s × (y + 1))`, inside the panel's line of 1 logical
    ///   pixel, which at a fractional scale is one partly covered device
    ///   pixel (K269 (3) at 0.75 and 0.5; at scale 2 the line on two
    ///   device pixels and the fill from `2 × (x + 1)`).
    RoundedHalfUp,
}

/// How a dialog's title beside its close button is centred down the header
/// on whole pixels, where the spare height is odd
/// ([`DialogWidget::title_placement`](crate::DialogWidget::title_placement)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogTitlePlacement {
    /// Kirigami's `Dialog`: a title `h` high beside the close button's box
    /// `b` high stands `r((b − h) / 2)` logical pixels below the box's top,
    /// `r(v)` being `floor(v + 0.5)`, `h` the title's text height, a
    /// fractional one too; the same as `ceil((b − H) / 2)`, `H = ceil(h)` the
    /// whole height Qt lays the title out in (K334's `8 + ceil((34 − h) /
    /// 2)` with the box at y 8 and 34 high): a whole logical pixel, the odd
    /// spare pixel above the title. `ceil((b − h) / 2)` on a fractional `h`
    /// is not the rule (K754: it misses 120 of 432 readings, `h` 25.01 to
    /// 25.9 and 27.3, one pixel low). At scales 1, 1.25 and 1.5, light and
    /// dark, K753 for whole heights 18 to 33 (216 of 216 readings) and K754
    /// for fractional ones 24.2 to 30.7 (432 of 432, the laid-out height
    /// `ceil(h)` in 864 of 864); and (kde-more.md K269 (4): a title
    /// 25 high beside the box 34 high at y 8 stands at y 13, 5 above it and
    /// 4 below, at scales 1 and 2, light; K334 (4): titles of 7, 8, 9, 11,
    /// 12, 13.5 and 14 pt, 18 to 35 high, at scale 1, 9, 11 and 13.5 pt at
    /// 2 too, the odd pixel above at 8, 12 and 13.5 pt, the title 35 high
    /// of 14 pt at the box's top; K405: below 1 the close button moves the
    /// title's ink 5 logical pixels down, to the device row
    /// `r(s × (Y + 5))`, `r(v)` being `floor(v + 0.5)` and `Y` its first
    /// logical row without the button, in 42 of 48 readings, one row lower
    /// in the other 6, at 0.8; K755: at 1.25 and 1.5 the title's ink rows
    /// follow from its logical place alone, with and without the button).
    ///
    /// Not measured: the title at 3 and above, a title wider than its room
    /// or of two lines, right to left, and a fractional height below 1 or
    /// one a font gives (K754's were set by a fixed line height).
    RoundedHalfUp,
}

/// How a table's column header lays its section separators and its bottom
/// line on device pixels, and where its sections stand from right to left
/// ([`ListWidget::header_line_placement`](crate::ListWidget::header_line_placement)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum HeaderLinePlacement {
    /// Qt's `QHeaderView` under Breeze: each line an aliased line one
    /// logical pixel wide on a logical column (the bottom line on a logical
    /// row), a section's lines clipped to the section's rect.
    ///
    /// * **Places.** Left to right a section's separator stands on its last
    ///   column, clipped to its rect; the last section draws none, and the
    ///   header's empty rest beyond it draws its own line on its first
    ///   column, unclipped (kde-more.md K458: section 0 from 0, 102 wide,
    ///   its line on 101, the rest from 199 its line on 199; K429). Right
    ///   to left each section's rect stands one column right of its
    ///   mirrored place, at `W − position − size + 1` in a header `W` wide,
    ///   its separator on the rect's first column, clipped to it; the last
    ///   section draws none here too, and the empty rest's line stands on
    ///   the rest's last column, unclipped (K454, at scales 2 to 0.5; K721,
    ///   at 1.25 to 4). The bottom line lies on the header's last logical
    ///   row, along each section and along the rest.
    /// * **Above scale 1** (K721's rule R): a line on the logical column or
    ///   row `x` covers the device pixels whose centre lies in
    ///   `(s (x − 1/2), s (x + 1/2)]`, `s` the scale: at 2 the device
    ///   pixels `[2x − 1, 2x + 1)`, at 4 `[4x − 2, 4x + 2)`. A section's
    ///   clip from `a` to `b` is its device span, from `r(s × a)` to
    ///   `r(s × b)`, `r(v)` being `floor(v + 0.5)`: it cuts each section's
    ///   bottom line at the section's start and, right to left, the inner
    ///   separator, which it cuts away whole at 1.5 with the header at
    ///   window x 10. Along its length a section's bottom line covers the
    ///   device columns whose centre lies in `(s a, s (b + 1/2)]`, `a` the
    ///   section's first logical column and `b` its last (K721): by it, at
    ///   2 a section from 0, 100 wide, ends on device column 198, not on
    ///   199, and not at the end of its device span.
    ///   Left to right the rest's bottom line, unclipped, starts at the last
    ///   separator's first device pixel. Measured with sections 102 and 97
    ///   wide, the header 30 high at window x 10 and 13, left to right and
    ///   right to left, at 1.25, 1.5, 1.75, 2, 3 and 4: the separators 12 of
    ///   12 left to right, the bottom line 24 of 24; at 2 also K163 left to
    ///   right (section 0 from 0, 100 wide, its separator on device columns
    ///   197 to 198) and K454 right to left (the outer line on 141 to 142,
    ///   the inner cut to 338).
    /// * **At scale 1 and below**: a line on the window's logical column
    ///   `c` covers the device column `floor(s × c)` where the clip leaves
    ///   it. Left to right every separator stands (K429, 28 of 28 at 1, 0.9,
    ///   0.8, 0.75, 0.7, 0.6 and 0.5; K458, 12 of 12 at 1 to 0.6); right to
    ///   left the outer line always and the inner one only where the
    ///   fraction of `s × c` is below 1/2, the column left of the clip
    ///   otherwise (K454, 14 of 14 at 1 to 0.5, with the header at window
    ///   x 10 and 13); K1086 confirms this separator rule at 0.9, 0.8 and
    ///   0.75 (72 of 72 left to right at each), right to left `x` being the
    ///   section's left column + 1. The bottom line covers the device row
    ///   `floor(s × y)`, `y` the header's last logical row, at alpha about
    ///   `s` (K152-cont: rows 21 and 14 of a header 30 high at 0.75 and
    ///   0.5).
    /// * **The sections' places** (K1085, probe Q48, at 1, 0.9, 0.8 and
    ///   0.75, both directions): every section on whole logical pixels, the
    ///   same at every scale; a section sized to its contents takes its
    ///   size hint, and the room left is split equally among the stretching
    ///   sections, the remainder `r` giving one more pixel to the first `r`
    ///   of them in logical order (three at 301: 101, 100, 100), right to
    ///   left alike.
    /// * **A section sized to its contents** (K1117, probe Q56, 3,774 of
    ///   3,774 readings at 1 and 0.75, both directions): its size is its
    ///   hint, the greater of the header's least section size
    ///   ([`ListWidget::header_min_section_size`](crate::ListWidget::header_min_section_size):
    ///   49 at Noto Sans 10 pt, 13 px, as probe Q56 read it; 46 under Qt's
    ///   own default font, K1146, so it follows the font)
    ///   and `12 + w + i + a`, `i` 14 on every section while the sort
    ///   indicator is shown, else 0, and `a` 26 with an icon (22 where the
    ///   label is empty), else 0, both inside the greater-of (an empty label
    ///   with the indicator and an icon: max(49, 12 + 0 + 14 + 22) = 49). A
    ///   sortable table shows the indicator before any sort (Qt's
    ///   `setSortingEnabled(true)` turns it on, at section 0: K1145),
    ///   so its 14 is there on every section of a sortable table, sorted or
    ///   not. A double click on a section's trailing handle sets the section
    ///   to the greater of this hint and its column's contents' width
    ///   (`sizeHintForColumn`; K1146, three cases, two runs). `w` is the
    ///   label's width in the **bold** copy of the header's font (its widest
    ///   line), though the header draws the label at its own weight. `w` is
    ///   the ceiling of the bold text's advance for 32 of 34 labels read
    ///   (`fonts::qt_advance` on the bold face, rounded up from its 1/64
    ///   px), not for 2 (a wider `QFontMetrics::size`, not explained).
    /// * **A dragged section's edge** (K1087, left to right; K1118, right to
    ///   left): the section is its size at the press plus `r(x) − r(x₀)`
    ///   from left to right and `r(x₀) − r(x)` from right to left, `x` and
    ///   `x₀` the pointer's logical x in the view, not mirrored, now and at
    ///   the press, `r(v)` = `floor(v + 0.5)` (36 of 36 moves left to right,
    ///   108 of 108 right to left, at each scale and start): below 1 a device
    ///   pixel moves the edge by 1 or 2 logical pixels.
    ///
    /// In the light scheme; in the dark one only left to right at scales 1
    /// and 2 (K163: the separator on device columns 197 to 198 at 2, as in
    /// the light one). Not measured: the dark scheme elsewhere, scales
    /// between those read, other fonts and header heights, lines wider
    /// than a logical pixel, a header whose sections fill it (no empty
    /// rest), and a vertical header.
    AliasedClipped,
}

/// How a popup's position is turned into device pixels at a fractional
/// scale, where rounding the whole position and rounding the offset from its
/// window land one pixel apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum PopupPlacement {
    /// The popup's device position is its global logical position `g`, as
    /// the platform holds it, times the scale `s`, rounded on each axis to
    /// the nearest pixel, halves up: `floor(s × g + 0.5)`, not the window's
    /// device position plus its rounded offset from the window. Inside its
    /// window it stands at that less the window's device position `W`:
    /// `floor(s × g + 0.5) − W`. `g` is the window's logical position `w`
    /// plus the popup's whole-pixel logical offset `o` in the window.
    ///
    /// On X11 (kde-more.md K558, 24 of 24 popups at scales 0.75 and 1.25)
    /// Qt holds `w` rounded to whole pixels, `w = floor(W / s + 0.5)`, so
    /// `g` is a whole number. A connector that takes its toolkit's exact
    /// `W / s` for `w` gets `s × g = W + s × o`, and the rule becomes the
    /// window's device position plus its rounded offset, which K558 refutes
    /// in 12 of 12 popups where the two differ: at scale 0.75 with the
    /// window at device x 76, Qt's `w` is 101 (`W / s` 101.33), a combo box's
    /// list 10 px in has `g` 111, and the list lands at device x 83, where
    /// the exact `w` gives 84.
    ///
    /// On Wayland under KWin (K559) the compositor holds `w` fractional (as
    /// 101.12) and places the popup from Qt's whole-pixel offset: the
    /// popup's device origin is `floor(s × (w + o) + 0.5)` and the window's
    /// `floor(s × w + 0.5)`. A Wayland client is told neither `w` nor `W`,
    /// so it cannot compute the popup's offset inside the window from this:
    /// one placed as a popup surface of its own gets the compositor's
    /// rounding from the whole-pixel offset alone; one a connector draws
    /// inside its window at `s × o` rounded may lie one device pixel from
    /// where KWin puts it, a limit the connector records.
    ///
    /// A context menu opened at the pointer (X11, K701 to K703, scales 1
    /// and 1.25): `g` is the pointer's logical position rounded to whole
    /// pixels (device 401, 302 at 1.25 is 320.8, 241.6, so `g` 321, 242 and
    /// the menu's first device row 303, one below the pointer's). Left to
    /// right the menu's top left corner stands at `g`; right to left its
    /// logical x is `g`'s less its width, so its last device column is the
    /// pointer's less one. Near the screen's edges: left to right at the
    /// right edge it slides to end at the screen's last column; right to
    /// left at the left edge it flips to the pointer's right, at `g`, not
    /// slid to the screen's first column; at the bottom, in both
    /// directions, it flips above the pointer, its logical y `g`'s less its
    /// height, not slid. How a press outside the open menu closes it is
    /// [`ContextMenuDismissal`]'s, a datum of its own.
    ///
    /// A context menu opened by the Menu key (kde-more.md K1186, probe Q65,
    /// X11, a table's menu at its current cell's centre; K1223, probe Q72, a
    /// list's and a tree's at their current index's,
    /// [`ListInteraction::QtItemView`](crate::ListInteraction::QtItemView)):
    /// its top left corner stands at the event's point `g` left to right,
    /// and right to left too, unlike a menu at the pointer, unless the
    /// pointer was last seen in the window within 3 pixels left of or above
    /// `g` to 2 right of or below it: then it stands as a menu at the pointer
    /// does, its logical x that pointer's less its width. A pointer that left
    /// the window from there still counts; one moved elsewhere in the window
    /// first does not. A menu for a cell scrolled out of view stands at its
    /// point, outside the window. `g` is the point the menu is opened at
    /// (the event's, or another a handler maps it to): the 3 and 2 pixels
    /// are counted from that point (K1223, lists and trees, both ways of
    /// asking for the menu). Measured at scale 1, light, one menu 79 x 153
    /// opened by `QMenu::popup`; not measured near the screen's edges.
    ///
    /// Measured on one screen with no window manager (Xvfb), in the light
    /// scheme, one menu 76 x 153 logical, opened by `QMenu::exec` at the
    /// pointer on a right press. Not measured: the dark scheme, the top
    /// edge, a menu larger than the room on both sides of the pointer or
    /// wider than the screen, a screen with panels, several screens, a real
    /// KWin session and Wayland, a menu opened by `QMenu::popup` or from a
    /// context-menu event, and how a logical position exactly half a pixel
    /// off rounds.
    ///
    /// The popup's size takes the same rounding (kde-more.md K408, K410,
    /// K132-cont; measured below 1 under Xvfb): a popup asked `L` logical
    /// pixels on an axis is laid `r(s × L)` device pixels, `r(v)` =
    /// `floor(v + 0.5)`, and its logical size becomes `r(r(s × L) / s)`
    /// ([`laid_size`](Self::laid_size)): a combo box's list asked 150 x 151
    /// is 151 wide at 0.75 and 152 high at 0.6 and 0.5, a `KColorCombo`'s
    /// asked 312 high is 313 at 0.8 and 311 at 0.7, all unchanged at 1 and
    /// 0.9 (21 of 21 popups). A top-level window takes the same rule, its
    /// logical place `r(r(s × v) / s)` too (K408: 105 of 105 sizes, 42 of 42
    /// places). Not measured: scales above 1.
    ///
    /// Under KWin's X11 display (Xwayland; K1084, 18 window places at 0.75,
    /// 1 and 1.25, both runs): Qt's `w` is `r(W / s)` and a menu opened at
    /// the window's logical point `o` lands at device `r(s × (r(W / s) +
    /// o))`, 72 of 72 at each scale; so a menu at the window's origin stands
    /// at `W` at 0.75 and 1, and one device pixel right of or below it in 6
    /// of 18 places at 1.25, each place the same in both runs: the pixel is
    /// set by `W`, not by chance. KWin moved no menu. Not measured: a real
    /// Plasma X11 session, a scale set in KWin.
    GlobalRounded,
}

impl PopupPlacement {
    /// The logical size, on one axis, of a popup asked `size` logical
    /// pixels at the scale `scale`: `r(r(scale × size) / scale)` under
    /// [`GlobalRounded`](Self::GlobalRounded) (K408, K410). The scale is
    /// taken as the decimal number it is written as (0.8, not the 0.800000012
    /// an `f32` holds), which K410's one tie needs: 312 at 0.8, 250 device
    /// pixels, 312.5, laid 313. The device size is
    /// [`device_size`](Self::device_size)'s, the product in `f64` rounded
    /// half up, as Qt rounds it (kde-more.md K1096: 0.7 × 165 gives 115);
    /// Qt's logical read-back is this size (K1098). `None` where `scale`
    /// is not a positive finite number of at most 1 (above 1 nothing was
    /// measured), or `size` is not finite.
    #[must_use]
    pub fn laid_size(self, scale: f32, size: f32) -> Option<f32> {
        let device = self.device_size(scale, size)?;
        let scale = decimal_scale(scale)?;
        match self {
            Self::GlobalRounded => Some((f64::from(device) / scale + 0.5).floor() as f32),
        }
    }

    /// The device size, on one axis, of a popup asked `size` logical pixels
    /// at the scale `scale`: `r(scale × size)` under
    /// [`GlobalRounded`](Self::GlobalRounded) (K408, K410), the scale taken
    /// as [`laid_size`](Self::laid_size) takes it, the product taken in
    /// `f64` (the scale the `f64` nearest its decimal) and rounded half up,
    /// as Qt does (kde-more.md K1096, K1097: 3588 of 3588 readings per run,
    /// about 184 distinct half-pixel products, at 0.7 to 0.95). So a decimal product of a half pixel whose
    /// `f64` product falls just below it rounds down (0.7 × 165 = 115.5,
    /// 115.4999… in `f64`: 115), one that is a half in `f64` too rounds up
    /// (0.75 × 42 = 31.5: 32). `None` where `scale` is not a positive finite
    /// number of at most 1 (above 1 nothing was measured), or `size` is not
    /// finite.
    #[must_use]
    pub fn device_size(self, scale: f32, size: f32) -> Option<f32> {
        if !size.is_finite() || scale > 1.0 {
            return None;
        }
        let scale = decimal_scale(scale)?;
        match self {
            Self::GlobalRounded => Some((scale * f64::from(size) + 0.5).floor() as f32),
        }
    }
}

/// `scale` as the decimal number its shortest written form is, in `f64`;
/// `None` where it is not a positive finite number.
fn decimal_scale(scale: f32) -> Option<f64> {
    if !(scale.is_finite() && scale > 0.0) {
        return None;
    }
    scale.to_string().parse().ok()
}

/// How a press outside an open context menu closes it: a behaviour of its
/// own, apart from where the menu is placed ([`PopupPlacement`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ContextMenuDismissal {
    /// A press outside the open context menu, of the right or the left
    /// button, closes it and is used up: it reaches no widget, neither the
    /// press nor its release (kde-more.md K705, K706). A right press outside
    /// opens no menu at its own point, and a left press on a push button
    /// neither presses nor clicks it. The keyboard focus stays where it was
    /// (K706: on the push button that held it, the window active). That a
    /// further right press then opens a menu at its point follows from K701,
    /// where a right press opens one; it was not measured after a dismissal.
    ///
    /// Measured on X11 with no window manager (Xvfb), in the light scheme,
    /// at scales 1 and 1.25, left to right and right to left, one menu
    /// opened by `QMenu::exec` at the pointer on a right press, the right
    /// press outside on the window's background (K705), the left press on
    /// the background and on a push button (K706). Not measured: a right
    /// press outside on a push button, the dark scheme, the middle button, a real KWin session and Wayland, a
    /// menu opened by `QMenu::popup` or from a context-menu event, other
    /// popups (a combo box's list, a menu bar's menu), and what look the push
    /// button under a left press shows after the menu closed (its pixels
    /// change; the hover look is likely, not verified).
    OutsidePressConsumed,
    /// WinUI's menu (windows-rows.md W-148): a press outside the open
    /// context menu closes it at the press. A left press is used up: the
    /// widget under it gets neither the press nor a click. A right press
    /// goes through to what lies there, whose own context menu then opens as
    /// that widget says; on the button the open menu belongs to, it closes
    /// the menu and opens no new one. A left press on the window's own title
    /// bar leaves the menu open, at its release too.
    ///
    /// Not measured: a press on the page where no widget lies, the middle
    /// button, a right press on the title bar.
    LeftPressConsumed,
}

/// Whether a dialog's accepting button stands before or after its rejecting
/// one, in the reading direction: a platform convention, not styling. Other
/// buttons may stand beside or between them
/// ([`DialogWidget::button_roles`](crate::DialogWidget::button_roles)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogButtonOrder {
    /// The accepting button after the rejecting one: GNOME, macOS, iOS.
    PrimaryRight,
    /// The accepting button before the rejecting one: Windows, KDE.
    PrimaryLeft,
}

/// What a button of a dialog's button row does, which decides its place in
/// the row ([`DialogWidget::button_places`](crate::DialogWidget::button_places)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogButtonRole {
    /// Asks for help (Help).
    Help,
    /// Resets the dialog's values (Reset, Restore Defaults).
    Reset,
    /// Answers yes (Yes).
    Yes,
    /// Answers no (No).
    No,
    /// An action of the application's own.
    Action,
    /// Accepts the dialog (OK, Save).
    Accept,
    /// Applies the changes (Apply).
    Apply,
    /// Discards the changes (Discard).
    Destructive,
    /// Rejects the dialog (Cancel, Close).
    Reject,
}

/// Which button of a dialog's button row is its default one: the button
/// drawn apart, which Return and Enter press.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogDefaultButton {
    /// No default button: none is drawn apart, and Return and Enter press
    /// no button.
    None,
    /// The first of the application's buttons of this role, in the order
    /// the application adds them (Save in Save, Ok, Cancel); no default
    /// button where the application has none of that role (K374).
    Role(DialogButtonRole),
}

/// Where a dialog's buttons stand along its footer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogButtonAlign {
    /// At the footer's leading end.
    Start,
    /// Centred along the footer.
    Center,
    /// At the footer's trailing end.
    End,
}

/// How a dialog's button row shares its width among the buttons it keeps in
/// one row ([`DialogWidget::button_row_shares`](crate::DialogWidget::button_row_shares)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogButtonShares {
    /// Each button as wide as its label needs while the row has the room, and
    /// an equal share at most where it has not. Kirigami's `Dialog`
    /// (kde-more.md K1070, probe Q47, light, scale 1,
    /// 33 widths from 1200 down to 100): each of the `n` standard buttons is
    /// `min(natural, floor((F − left − right − gap × (n − 1)) / n))`
    /// wide, `F` the footer's width, `left` and `right` its padding
    /// ([`DialogWidget::footer_padding`](crate::DialogWidget::footer_padding),
    /// 8 and 8 there), `gap` its
    /// [`button_gap`](crate::DialogWidget::button_gap) (6); the row ends at
    /// the footer's right padding. There is no least width: a wider label is
    /// cut first, and the room a narrower button leaves goes to no other (OK
    /// 84 beside Restore Defaults 87 of its 88). The application's own
    /// actions in the footer never narrow: each keeps its natural width, at
    /// the right end while there is room, then from the left padding on and
    /// past the dialog's right edge.
    ///
    /// Not measured: whether a cut label is elided; right to left; another
    /// scale.
    EqualUpToNatural,
    /// The row's width, its padding left out, in equal shares at every
    /// width, each button as wide as its share and not as its label; one
    /// whose label and padding need more than the share has what they need,
    /// and those after it share what is left. Shares lie
    /// [`button_gap`](crate::DialogWidget::button_gap) apart. Read of
    /// WinUI's `ContentDialog`: 85, 89 and 80 wide in a row of 270, the
    /// shares 84.67 and "Secondary" 89 (windows-rows.md W-39).
    Equal {
        /// The fewest shares the row is divided into, at least 1. Fewer
        /// buttons take the shares at the row's trailing end, and the others
        /// stay empty: with 2 a lone button is half the row, with 1 the
        /// whole row.
        min_shares: u32,
    },
}

/// Where a dialog's title, its body text and its icon stand along the
/// dialog ([`DialogWidget::text_align`](crate::DialogWidget::text_align)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogTextAlign {
    /// At the leading edge of the content.
    Start,
    /// Centred, every line of them.
    Center,
    /// At the leading edge where the dialog has a body text under its title,
    /// or the check box that keeps it from being shown again; else centred.
    /// Another control of the application's in it changes nothing: with the
    /// title and that control alone they are centred (macOS 26's `NSAlert`
    /// with an accessory view, macos-rows.md F2D-3.3, MAC-58.8).
    StartWithBody,
    /// At the leading edge where the dialog holds a control of the
    /// application's or the check box that keeps it from being shown again,
    /// or a body text of `body_lines` lines or more; else centred. macOS 27's
    /// `NSAlert` (macos-rows.md MAC-58.8).
    StartWithContent {
        /// The fewest lines of the body text, as the dialog breaks it, that
        /// put it at the leading edge; at least 1. Of macOS 27's alert one
        /// line was read centred and twelve leading, and nothing between.
        body_lines: u32,
    },
}

/// Which lines a dialog's
/// [`area_line`](crate::DialogWidget::area_line) stands for, and when they
/// are drawn ([`DialogWidget::area_line_placement`](crate::DialogWidget::area_line_placement)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogAreaLinePlacement {
    /// One under the header and one above the footer, both while the content
    /// scrolls, wherever it is scrolled to. Kirigami's `Dialog` (kde-more.md
    /// K136).
    HeaderAndFooter,
    /// One above the footer alone, and only while more of the content lies
    /// below the edge: none where it is scrolled to its end or fits, and
    /// none under the header. libadwaita's `AdwAlertDialog` (gnome-rows.md
    /// GN-92.11, measured at the top, in the middle and at the end: it comes
    /// and goes in one frame).
    FooterOverMore,
    /// One above the footer alone, always: whether the content scrolls or
    /// fits, wherever it is scrolled to, and none under the header. Since it
    /// never goes, it has room of its own between the two, over the footer's
    /// fill ([`DialogWidget::button_row`](crate::DialogWidget::button_row)).
    /// WinUI's `ContentDialog` (windows-rows.md W-16, W-39, measured: the
    /// content's last row, the line's, the command area's 80 from the next).
    FooterAlways,
}

/// Where a dialog is placed on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum DialogPlacement {
    /// Centred over the window it belongs to.
    Centered,
}

/// Where a title stands along its edge: a group box's along its top edge, a
/// table header's in its section, a window's along its title bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum TitleAlign {
    /// At the leading edge.
    Start,
    /// Centred between the two edges.
    Center,
    /// At the trailing edge.
    End,
}

/// Where a group box's title stands to its frame
/// ([`GroupBoxWidget::title_placement`](crate::GroupBoxWidget::title_placement)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum TitlePlacement {
    /// Inside the frame, at its top, above the content.
    Inside,
    /// On top of the frame, outside it: the frame begins where the title
    /// ends.
    Above,
}

/// How a piece lower than the room it is centred in is put on whole logical
/// pixels where the spare room is odd: a tool bar's item in its row
/// ([`ToolbarWidget::item_centring`](crate::ToolbarWidget::item_centring)), a
/// menu item's label in the item
/// ([`MenuWidget::label_centring`](crate::MenuWidget::label_centring)). The
/// field's doc names what it was measured on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum WholePixelCentring {
    /// A piece `h` high in a room `H` high stands at the room's top plus
    /// `floor((H − h) / 2)`, the odd spare pixel below it.
    OddPixelBelow,
}

/// What a checkable menu item shows for its state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum MenuCheckStyle {
    /// A bare mark, shown only where the item is checked.
    Mark,
    /// The whole check box or radio button, shown checked or not.
    Indicator,
}

/// Which end of an expander's header row its disclosure arrow sits at.
/// Leading and trailing follow the reading direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ArrowSide {
    /// Before the title, at the row's start: KDE, macOS.
    Leading,
    /// After the title, at the row's end: GNOME, Windows.
    Trailing,
}

/// Which side of a switch's track its label sits at. Leading and trailing
/// follow the reading direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum LabelSide {
    /// Before the track: GNOME, Android, macOS, iOS.
    Leading,
    /// After the track: KDE, Windows.
    Trailing,
}

/// Which edge of the active tab its indicator line lies along, for tabs above
/// their pages. Tabs below their pages mirror it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum TabIndicatorSide {
    /// Along the tab's top edge, away from its page: KDE.
    Top,
    /// Along the tab's bottom edge, next to its page: GNOME, Material.
    Bottom,
}
