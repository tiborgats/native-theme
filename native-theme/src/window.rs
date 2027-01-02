//! Window chrome.

use std::sync::Arc;

use super::geometry::{CornerRadius, Corners, Edges, ShadowLayer, Stroke};
use super::layout::TitleAlign;
use super::query::{ControlSize, GroupPosition, Orientation, StyleQuery, Surface, WidgetState};
use super::rules::{IconProp, PartProp, RuleBuilder, RuleSet};
use super::style::{IconStyle, PartStated, PartStyle, TextStyle};
use super::widgets::WidgetOrigin;

/// A set of a rectangle's edges, as bits of a `u8`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct EdgeFlags(u8);

impl EdgeFlags {
    /// No edge.
    pub const NONE: Self = Self(0);
    /// The top edge.
    pub const TOP: Self = Self(1 << 0);
    /// The right edge.
    pub const RIGHT: Self = Self(1 << 1);
    /// The bottom edge.
    pub const BOTTOM: Self = Self(1 << 2);
    /// The left edge.
    pub const LEFT: Self = Self(1 << 3);
    /// Every edge.
    pub const ALL: Self = Self(0x0F);
}

bit_set!(EdgeFlags, u8);

/// A button of a window's title bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum CaptionButtonKind {
    /// Closes the window.
    Close,
    /// Minimises the window.
    Minimize,
    /// Maximises the window.
    Maximize,
    /// Restores a maximised window.
    Restore,
    /// The window's icon (the application's), at the size and place of its
    /// caption rules; how it fits and which icon stands for none is
    /// [`WindowChrome::window_icon_rule`]'s, and so is what a press on it
    /// does.
    WindowIcon,
}

/// The title bar's buttons and the window's icon at its leading and
/// trailing ends (GNOME's `button-layout`, KDE's `kwinrc`).
///
/// Leading, trailing and the order of each list are read in the title bar's
/// direction, [`ThemeContext::title_bar_direction`](crate::ThemeContext::title_bar_direction):
/// from right to left the leading end is the right one, and each list runs
/// from right to left.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct CaptionLayout {
    /// The buttons at the leading end.
    pub leading: Arc<[CaptionButtonKind]>,
    /// The buttons at the trailing end.
    pub trailing: Arc<[CaptionButtonKind]>,
}

impl CaptionLayout {
    /// A layout of these fields.
    #[must_use]
    pub fn new(leading: Arc<[CaptionButtonKind]>, trailing: Arc<[CaptionButtonKind]>) -> Self {
        Self { leading, trailing }
    }
}

/// Geometry-only window presentation state. Active vs. inactive comes from
/// [`ThemeContext::window_active`](crate::ThemeContext::window_active), which
/// keeps window chrome, selections, and controls coherent without a separate
/// `active` flag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct WindowState {
    /// The window is maximized.
    pub maximized: bool,
    /// The window is full screen.
    pub fullscreen: bool,
    /// The edges at which the window is tiled against the screen or another
    /// window.
    pub tiled: EdgeFlags,
}

/// What a window's frame does where the window is tiled at any edge.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct TiledFrame {
    /// Whether the frame keeps its outer shadows; `false`: its inset
    /// shadows alone.
    pub keeps_shadows: bool,
    /// Whether all four corners square, the title bar's too; `false`: only
    /// the frame's corners that touch a tiled edge.
    pub squares_every_corner: bool,
    /// The frame's line in place of the normal frame's,
    /// [`Stroke::None`] where it has none there; `None` where no source
    /// states it: the normal frame's line. A maximized or full-screen window
    /// that is tiled too keeps the line of that state.
    pub line: Option<Stroke>,
    /// How far inside the frame's edge that line's centre lies, in logical
    /// pixels, as [`PartStyle::stroke_inset`] counts, and below zero for a
    /// line outside the edge: less half its width where it lies round the
    /// frame, touching it. `None`: half its width, the line just inside the
    /// edge. Read only where [`line`](Self::line) is stated.
    pub line_inset: Option<f32>,
}

impl TiledFrame {
    /// A tiled frame of these fields, its line the normal frame's.
    #[must_use]
    pub fn new(keeps_shadows: bool, squares_every_corner: bool) -> Self {
        Self {
            keeps_shadows,
            squares_every_corner,
            line: None,
            line_inset: None,
        }
    }
}

/// Where and when a window draws its tools area
/// ([`WindowChrome::tools_area_placement`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum ToolsAreaPlacement {
    /// Qt's `QMainWindow` under Breeze, as probe Q42 measured it:
    ///
    /// * **Who draws it.** The application's main window draws it as its
    ///   own paint, after its fill ([`WindowChrome::frame`]'s) and under its
    ///   children; the bars draw no line of their own (kde-more.md K950). A
    ///   plain window draws none (K950).
    /// * **The foot.** [`foot_row`](Self::foot_row)'s row F: the lowest top
    ///   tool bar's last row, or, with the menu bar alone, the row under it
    ///   (K950: 30 → 30, 42 → 41, 30 + 42 → 71; kde.md B21: the lowest tool
    ///   bar).
    /// * **The block.** The logical rows 0 to F across the whole width, in
    ///   [`WindowChrome::tools_area`]'s `fill`. The line on row F across the
    ///   whole width, in the bottom side's paint and width of its `stroke`,
    ///   aliased. With no menu bar and no top tool bar (a tool bar at the
    ///   bottom or a side, a status bar alone, none), there is no block and
    ///   the line is on row 0 (K951).
    /// * **The order.** The line is drawn over the top bars' own fills and
    ///   under whatever lies below them. Content that paints over row F
    ///   hides it: with the menu bar alone, an opaque central view covers it;
    ///   under a tool bar the line stays, in the bar's last row (K951).
    /// * **Device rows.** Above scale 1 the line covers the device rows of
    ///   K721's rule R ([`HeaderLinePlacement`](crate::HeaderLinePlacement)):
    ///   at 2, rows 2F − 1 and 2F (K950: 59 and 60, 81 and 82), and the block
    ///   covers device rows 0 to 2F + 1 (K950: 61, 83). With neither bar the
    ///   line on row 0 is drawn with a pen of 2.002 and covers device rows 0
    ///   and 1 at 2 (K950 as amended: a `QMainWindow` with neither bar, with a
    ///   tool bar at the bottom or at the left, and a `QDialog`). At 1.25 and
    ///   1.5, light and dark, the same rule: the line on one device row, or
    ///   two (44 and 45 under a menu bar 30 high at 1.5), and the block to
    ///   the row before `r(s (F + 1))`, `r` K721's rounding (38, 52 and 89 at
    ///   1.25); on row 0 the line's pen is 1.001 × s and covers row 0 alone
    ///   (K1016). [`line_device_rows`](Self::line_device_rows) gives them.
    ///   A child widget that paints below the bars paints over the line's
    ///   second device row: a central text view under the menu bar leaves the
    ///   line on row 44 alone at 1.5 and on row 59 alone at 2 (K1016).
    /// * **Colours.** The same line in an active and an inactive window
    ///   (K951, kde.md B17).
    /// * **A `QDialog`** draws the same line at row 0 (K950); kde-breeze's
    ///   dialog is Kirigami's, so this variant does not apply to the dialog.
    /// * **Other bars.** A tool bar at the bottom or at a side: no block, no
    ///   line at its edge, the window's fill under it, active and inactive;
    ///   the line on row 0 across a left bar's top row (K971).
    ///
    /// Under kde-breeze the bars state no fill, so the block and the line show
    /// through them.
    ///
    /// Not measured: other fractional scales and scales below 1; the dark
    /// scheme at 2; two stacked top tool bars (B21's source reading only); a
    /// Kirigami `ApplicationWindow`.
    QtMainWindow,
}

impl ToolsAreaPlacement {
    /// The tools area's foot, row F, in logical pixels from the window's
    /// client top, from the menu bar's height and the summed height of the
    /// top tool bars, each `None` where the window has none (a hidden menu
    /// bar is none, and so is a height of 0 or below, or not a number): with
    /// top tool bars, `menu + tools − 1`, the lowest tool bar's last row;
    /// with the menu bar alone, `menu`, the row under it; with neither,
    /// `None`: no block, and the line on row 0 (kde-more.md K950, K951).
    #[must_use]
    pub fn foot_row(
        self,
        menu_bar_height: Option<f32>,
        top_tool_bars_height: Option<f32>,
    ) -> Option<f32> {
        let present = |height: Option<f32>| height.filter(|height| *height > 0.0);
        match self {
            Self::QtMainWindow => match (present(menu_bar_height), present(top_tool_bars_height)) {
                (Some(menu), Some(tools)) => Some(menu + tools - 1.0),
                (None, Some(tools)) => Some(tools - 1.0),
                (Some(menu), None) => Some(menu),
                (None, None) => None,
            },
        }
    }

    /// The first and the last device row the tools area's line covers at
    /// the display scale `scale`, `foot` being [`foot_row`](Self::foot_row)'s
    /// row F (`None`: the line on row 0). On row F, the rows of K721's rule R:
    /// those whose centre lies in `(s (F − 1/2), s (F + 1/2)]`, row F at 1, at
    /// 2 rows 2F − 1 and 2F. On row 0, row 0 alone at 1, 1.25 and 1.5, rows 0
    /// and 1 at 2. Measured at 1, 1.25, 1.5 and 2 (kde-more.md K950, as
    /// amended 2026-12-25; K951; K1016): `None` at every other scale.
    #[must_use]
    pub fn line_device_rows(self, foot: Option<f32>, scale: f32) -> Option<[f32; 2]> {
        match self {
            Self::QtMainWindow => {
                if ![1.0, 1.25, 1.5, 2.0].contains(&scale) {
                    return None;
                }
                Some(match foot {
                    None if scale == 2.0 => [0.0, 1.0],
                    None => [0.0, 0.0],
                    Some(row) => {
                        let (scale, row) = (f64::from(scale), f64::from(row));
                        let first = (scale * (row - 0.5) - 0.5).floor() + 1.0;
                        let last = (scale * (row + 0.5) - 0.5).floor();
                        [first as f32, last as f32]
                    }
                })
            }
        }
    }
}

/// How a title bar fits the window's icon and which icon stands for none
/// ([`WindowChrome::window_icon_rule`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// no `Default`: the type stands only in `Option` fields, where a default would be an invented value
#[non_exhaustive]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum WindowIconRule {
    /// KWin's decoration (Breeze), at the box of
    /// [`caption_button`](WindowChrome::caption_button)`(WindowIcon, _)` (its
    /// `min_size` = `max_size`) placed by its margin from the title bar's top
    /// corner at its leading end, in
    /// [`ThemeContext::title_bar_direction`](crate::ThemeContext::title_bar_direction).
    ///
    /// * **Right to left** (kde-more.md K972): KWin's own locale mirrors the
    ///   whole bar. The box is 4 from the right edge; close is at the left
    ///   end, then maximise and minimise (the layout read right to left); the
    ///   caption stays centred; the icon itself is not mirrored. The
    ///   application's direction mirrors nothing, so a preset lays the chrome
    ///   out in `title_bar_direction`, not in
    ///   [`direction`](crate::ThemeContext::direction).
    /// * An icon at least as large as the box is drawn scaled to it, at
    ///   [`caption_icon`](WindowChrome::caption_icon)`(WindowIcon, _).size`.
    ///   A smaller one is drawn at its own size, centred in the box, not
    ///   scaled up (kde-more.md K952: 64 px at 20 on (4, 4) to (23, 23);
    ///   16 px on (6, 6) to (21, 21); K953: a theme icon's 20 px pixmap at
    ///   (4, 4)).
    /// * A window with no icon gets the freedesktop icon `wayland` at the
    ///   box's size (K953: kwin_wayland 6.8.4, no icon set; whether a
    ///   desktop file's icon comes first is not measured). It is loaded only
    ///   under the freedesktop icon set; under another set, no icon (never
    ///   another set's).
    /// * **A monochrome theme icon** (one ink colour, as Breeze's action icons
    ///   such as `document-edit`) is drawn in
    ///   [`caption_icon`](WindowChrome::caption_icon)`(WindowIcon, _).color`,
    ///   which kde-breeze states as the Header set's text colour, its
    ///   Inactive group's in an inactive window (K970: #232629 light,
    ///   #fcfcfc dark); a colour icon (`wayland`, an application's pixmap)
    ///   in its own colours (K953). Under a scheme with no Header group
    ///   (KWin's title bars then `[WM]`'s or the Window set's) the
    ///   monochrome icon takes `[WM] activeForeground`, its
    ///   `inactiveForeground` in an inactive window, each where the scheme
    ///   states it (K1143), and with no `[WM]` group either the Window
    ///   set's text colour in both (K1144).
    /// * The box and the place are the same active and inactive (K952).
    /// * **A press** on the icon opens the window manager's window menu at
    ///   its release, nothing at the press, its top left corner at the box's
    ///   left edge and its last row; hovering it shows the tooltip "Window
    ///   menu" (K969). The menu is the window manager's own, drawn in the
    ///   Breeze style.
    ///
    /// * **The title font** (kde-more.md K1106 to K1111): KWin lays its bar
    ///   by its decoration font, `[WM] activeFont` alone (unset Noto Sans 10;
    ///   an inactive window takes the active font too). A fit to 22 measured
    ///   cases, which reproduces all their readings and is traced in no
    ///   source: with T the height in pixels of the font's tight box round
    ///   "M" as Qt measures it, g = 2 · ceil(T / 2) and s = floor(g / 4), the
    ///   bar is 2g + 4s high, the icon's box and each button 2g square, the
    ///   box at (2s, 2s), and the buttons 2g + 2s apart (K1107 to K1109).
    ///   Under the default font (T 9) that is 28, 20 at (4, 4) and 24 (K952,
    ///   K972, K988, at scale 1); Noto Sans 14 gives 40, 28 at (6, 6) and 34.
    ///   T is the hinted glyph's height: a second fit (K1119 to K1123,
    ///   2418 of 2418 readings) gives it from a face's own tables for a
    ///   TrueType face whose "M" stands on the baseline and is as high as
    ///   its "H", under fontconfig's slight hinting at the scale 1, and for
    ///   no other face. Breeze's button size (breezerc `[Windeco]
    ///   ButtonSize`) sets the button B = k g (k 1, 1.5, 2, 2.5 or 3.5), the
    ///   bar then max(B, H) + 4s with H the font's height (K1133, K1135).
    ///   kde-breeze states the bar's height, the box with its margin and the
    ///   buttons' square with theirs by these fits: under the default font,
    ///   Noto Sans 10 upright at the default weight or bold, at the default
    ///   button size 28, 20 at 4 and 20 at 4 (pitch 24); under another font
    ///   or button size only at the scale 1, the title font's hint style
    ///   (fontconfig's for its own family) slight or unread, the
    ///   antialiasing greyscale or unread (Q54 ran greyscale; subpixel
    ///   rendering was not read), a pixel size of 6 to 48 (the sizes Q54
    ///   read), and a face the reader computed T for; H is the face's
    ///   `height()`, not its `lineSpacing()`, where the two differ (K1154,
    ///   17 of 17 cases). None of them under a `[WM]
    ///   activeFont` the reader could not read, under a font DPI forced to
    ///   another than 96 in an X11 session (kcmfonts `forceFontDPI` above 0,
    ///   which Plasma applies on X11 alone, 0 meaning unset,
    ///   docs/platform-facts.md §1.3.7; how KWin on X11 lays its bar under it
    ///   was not read: K1140 to K1142 forced the DPI in other ways, in a
    ///   virtual KWin Wayland, which kept its 96 DPI size), or under a kwinrc border
    ///   size Q55 did not read.
    ///
    /// * **The buttons' place** (K1131, K1134, K1135): every drawn item of
    ///   kwinrc's layout is B square, its top 2s below the bar's, 2s from its
    ///   neighbours on either side, and the outermost of each end b + 2s from
    ///   the frame's edge, b the side border, k · s for kwinrc's
    ///   `BorderSize` (k: `None` and `NoSides` 0, `Tiny` 1, `Normal` 2,
    ///   `Large` 3, `VeryLarge` 4, `Huge` 5, `VeryHuge` 6, `Oversized` 10;
    ///   `BorderSizeAuto` true or unset takes none, false with no size
    ///   `Normal`); the bar stays max(B, H) + 4s. So each kind's margin lies
    ///   toward the end that holds it, stated where the layout holds the kind
    ///   at one end alone. The bottom border equals the sides from `Normal`
    ///   up, `None`'s is 0, `Tiny`'s max(s, 4) and `NoSides`' s + 3 (K1136,
    ///   K1137: fits over s 2 to 6, stated there alone); every border pixel is
    ///   the bar's fill, opaque, the outer corners rounded as the top ones, a
    ///   1 px outline just outside them (K1138):
    ///   [`frame_borders`](WindowChrome::frame_borders). A
    ///   spacer (`_`) is floor(B / 2) wide with 2s on each side; keep above
    ///   (`F`) and keep below (`B`) are drawn as buttons; `S`, `H` and `N`
    ///   took no room where read, and `L` is dropped. The model has no kind
    ///   for these and carries no layout holding them: where kwinrc's holds
    ///   one, the reader states none
    ///   ([`SystemOverrides::caption_layout_unread`](crate::SystemOverrides::caption_layout_unread)),
    ///   the preset no [`caption_layout`](WindowChrome::caption_layout), and
    ///   no field states these widths. Side
    ///   borders were read at the default button size alone, and each border
    ///   size at a few s alone (`Normal`, `Large` and `Oversized` at 2 and 3;
    ///   `None`, `VeryLarge`, `Huge`, `VeryHuge` and `BorderSizeAuto` false
    ///   with no size at 2; `Tiny` and `NoSides` at 2 to 6); kde-breeze
    ///   states the borders and the outermost items' margins there alone; a
    ///   maximized window's margins with side borders were not read.
    /// * **The input areas** (K1130, K1129): of a normal window, the button's
    ///   box (the 2s between two buttons answers to none); of a maximized
    ///   one, minimize and restore from the screen's top edge to the box's
    ///   foot, close from the top and the trailing edge.
    /// * **Hover and press** (K1124 to K1127): a filled circle 0.9 B across,
    ///   centred in the button's box, no outline (its pixel box
    ///   floor(c − 0.45 B) to ceil(c + 0.45 B) − 1 about the centre c);
    ///   the fill is [`caption_button`](WindowChrome::caption_button)`(kind,
    ///   HOVER | PRESSED).fill` (corners a pill, drawn at 0.9 of the box).
    ///   Hovered: minimize, maximize and restore the foreground, close
    ///   n.lighter(150) active and n inactive; pressed: the foreground at
    ///   30 % over the bar, close n.darker(200), not floor(n / 2) (Qt's
    ///   `QColor` calls, in its 16-bit HSV; K1165, K1166); n the scheme's
    ///   `[Colors:Header][Inactive] ForegroundNegative`, in an active window
    ///   too (K1150, K1151; Breeze's #da4453 gives #ff98a2, #da4453 and
    ///   #6d2229), without that subgroup the Header group's (K1213 to
    ///   K1215); the Window set's where the group read lacks the key (K1168,
    ///   K1169); taken through the inactive effects where they are on, in an
    ///   active window too, against the inactive title bar's ground: with
    ///   the subgroup its background, the Window set's stand-in too (K1207
    ///   to K1209), without it the Header group's (K1213 to K1215, probe
    ///   Q71), light and dark; the Header group without the key and without
    ///   the subgroup, the effects on, takes the Window set's through them
    ///   over the Header group's background (K1233, probe Q73). Without
    ///   both Header groups n is the Window set's: with `[WM]` the
    ///   `[Colors:Window]` one, as written (K1152, K1191), where it lacks
    ///   the key 237,21,2, as written, light and dark, the effects on or off
    ///   (K1236), the client's negative text 218,68,83 there; without `[WM]` the
    ///   `[Colors:Window][Inactive]` subgroup's where the scheme has it, else
    ///   the `[Colors:Window]` one (K1167, K1187, K1189), taken through the
    ///   inactive effects where they are on, in an active window too (K1190;
    ///   the fills within 1 of the rule); where the Window group or its
    ///   subgroup lacks the key, n is the built-in 218,68,83 (Breeze's own
    ///   #da4453), whatever the file holds near it (K1189, K1225 to K1227,
    ///   light and dark), through the effects where they are on as a key
    ///   written is (K1232, probe Q73); the same under both Header groups
    ///   where none of the three groups holds the key (K1237), and under the
    ///   Header group alone with the effects on (K1233; with them off not
    ///   read, and none is stated). A Window key with a comma that is no
    ///   colour counts as missing (K1234); an empty `ForegroundNegative`
    ///   lights no close fill and draws no close glyph (K1235), and none is
    ///   stated. Where the Window set's `ForegroundNormal` is an invalid
    ///   colour (an empty value or a word, "abc"), the bar read from the
    ///   Window set with the effects off, KWin draws the title black and the
    ///   minimize, maximize and restore glyphs and the resting close glyph
    ///   not at all, hovering those three lighting nothing, the close fills
    ///   as above (K1235, light and dark): their fills and glyph colours are
    ///   not stated (their press not measured). The foreground is the title's text: the Header set's, in an
    ///   inactive window the inactive title's (`[Colors:Header][Inactive]`'s
    ///   where the scheme has it, else the Header group's own, through the
    ///   inactive effects over its own background where they are on), the
    ///   Window and Button sets' and `[WM]` changing nothing (K1170, K1207
    ///   to K1211; K1213 to K1217 without the subgroup, the resting glyphs
    ///   in it too). Without both Header groups and with `[WM]`, it is
    ///   the title's: `[WM] activeForeground`, in an inactive window
    ///   `inactiveForeground`, as written, each where stated, the other sets'
    ///   text and the inactive effects changing nothing (K1152, K1191);
    ///   under a palette, whose title text was not read there, none. Without
    ///   `[WM]` either, the title's text, the Window set's `ForegroundNormal`
    ///   on its `BackgroundNormal`, in an inactive window the inactive title's
    ///   text on its bar: the `[Colors:Window][Inactive]` subgroup's where the
    ///   scheme has it, through the inactive effects where they are on
    ///   (K1167, K1187, K1188, K1190, light and dark; maximize and restore as
    ///   minimize, K1192). The glyph is drawn in the bar's own
    ///   fill while lit ([`caption_icon`](WindowChrome::caption_icon)): the
    ///   close glyph wherever the close fills are stated (K1164, under every
    ///   n and every title-bar source read, its centre the bar's colour at
    ///   0.93 to 0.96 coverage), the others read under a Header group alone. A
    ///   press stays drawn while held off the button, and a release off it
    ///   does nothing; a press leaves an inactive window inactive. No fade:
    ///   each look in the next frame.
    /// * **The glyphs** (K1128, at B 20, boxes in the button's): minimize a
    ///   chevron down 12 × 7 at (4..15, 7..13); maximize a chevron up 12 × 7
    ///   at (4..15, 6..12); close an X 10 × 10 at (5..14, 5..14); restore a
    ///   square on its corner 12 × 12 at (4..15, 4..15); strokes about 1 px
    ///   wide (1.03 measured); in the foreground at rest, the inactive
    ///   window's the same. At other B they were read by eye alone.
    /// * **A maximized window** (K1129): the bar as high as the normal one
    ///   (28 under the default font), no rounded corners, the buttons at the
    ///   normal offsets from the trailing edge, restore in maximize's place.
    /// * **The caption** (K1132, 1360 widths read): its text in the title
    ///   font, centred on the whole bar, start c = (W − advance) / 2, within
    ///   the room [L, R): L the leading group's last drawn item's far edge +
    ///   2s (the frame's edge + 2s where it draws none; 2s more where a hidden
    ///   `S` ends that group), R the trailing group's first item's near edge
    ///   − 2s. Where c < L it starts at L; else where it would end past R it
    ///   ends at R; the text is elided in the middle with "…" to R − L
    ///   (Qt's `ElideMiddle`), from 120 to 132 wide "…" alone and at 116 and
    ///   less nothing (at the default font).
    ///
    /// Not measured: a title font below 6 pt or above 48 px; a user's own font
    /// configuration (hinting); a
    /// title bar at a scale other than 1; what in KWin's locale turns the
    /// direction; a left-aligned caption from right to left; what KWin
    /// draws for a title font string it cannot read; the caption's room
    /// under other fonts, button sizes and border sizes; an inactive
    /// maximized window's buttons (its bar's fill and square corners were
    /// read, K988, K1052).
    KWinDecoration,
}

/// A window frame's style, and that style's inset shadows alone, which a
/// tiled window's frame keeps.
#[derive(Clone, Debug, PartialEq)]
struct FrameStyle {
    style: PartStyle,
    inset_shadows: Option<Arc<[ShadowLayer]>>,
}

impl FrameStyle {
    fn new(style: PartStyle) -> Self {
        let inset_shadows = style.shadows.as_ref().and_then(|layers| {
            if layers.iter().all(|layer| layer.inset) {
                return Some(Arc::clone(layers));
            }
            let inset: Vec<ShadowLayer> =
                layers.iter().filter(|layer| layer.inset).copied().collect();
            (!inset.is_empty()).then(|| Arc::from(inset))
        });
        Self {
            style,
            inset_shadows,
        }
    }
}

/// A rule set of part styles keyed by a caption button's kind.
type CaptionPartRules = RuleSet<PartStyle, PartProp, Option<CaptionButtonKind>>;
/// A rule set of icon styles keyed by a caption button's kind.
type CaptionIconRules = RuleSet<IconStyle, IconProp, Option<CaptionButtonKind>>;

/// A window's chrome: its frame, title bar, title, and caption buttons.
/// Modal backdrop dimming lives on [`ColorRoles::scrim`](crate::ColorRoles::scrim).
///
/// It holds the frame and title bar resolved for a normal window and for a
/// maximized or full-screen one; where `state.tiled` has an edge,
/// `frame(state)` squares the corners [`tiled`](Self::tiled) names and drops
/// the outer shadows by value unless it keeps them, and `title_bar(state)`
/// squares its corners where `tiled` squares every corner, so every query
/// allocates nothing.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WindowChrome {
    /// Native or synthesized.
    pub origin: WidgetOrigin,
    /// The title bar's buttons and the window's icon at its two ends;
    /// `None` where no source states the platform's buttons, and where the
    /// system states a layout the reader could not read
    /// ([`SystemOverrides::caption_layout_unread`](crate::SystemOverrides::caption_layout_unread))
    /// (an empty layout is a stated "no buttons").
    pub caption_layout: Option<CaptionLayout>,
    /// What the frame does where the window is tiled at any edge; `None`
    /// where no source states it, and then, as with both fields `false`,
    /// only the corners touching a tiled edge square and the frame keeps
    /// its inset shadows alone.
    pub tiled: Option<TiledFrame>,
    /// Whether a full-screen window keeps its title bar; `None` where no
    /// source states it. Where it is `Some(false)` the platform draws no
    /// title bar at full screen, whatever [`title_bar`](Self::title_bar)
    /// gives for that state.
    pub fullscreen_title_bar: Option<bool>,
    /// Where and when the window draws its
    /// [`tools_area`](Self::tools_area); `None`: the toolkit's own window
    /// background, and a connector draws nothing of it.
    pub tools_area_placement: Option<ToolsAreaPlacement>,
    /// How the title bar fits the window's icon, the
    /// [`CaptionButtonKind::WindowIcon`] of
    /// [`caption_layout`](Self::caption_layout), and which icon stands for
    /// none; `None`: the toolkit's own title bar, and the theme places no
    /// icon.
    pub window_icon_rule: Option<WindowIconRule>,
    /// The widths of a normal window's frame borders beside and below its
    /// client area, in logical pixels (`top` 0: the title bar stands there),
    /// drawn in the title bar's [`fill`](PartStyle::fill) inside the frame's
    /// outline, their outer corners rounded as the frame's; `None` where no
    /// source states them. A maximized window's are not stated here.
    pub frame_borders: Option<Edges>,
    /// Where the title stands along the title bar, `Start` after the buttons
    /// and the icon at the leading end; `None` where no source states it
    /// (the toolkit's own place). A title too long for its place is the
    /// toolkit's to move or to shorten.
    pub title_align: Option<TitleAlign>,
    /// The opacity, while the window is inactive, of what the application
    /// itself puts in the title bar (its buttons, its fields, its search),
    /// drawn with the rest of it as one group; `None` where no source states
    /// it: it looks as in an active window. It holds for that content alone:
    /// the bar's fill, the title and the caption buttons are stated as an
    /// inactive window shows them
    /// ([`ThemeContext::window_active`](crate::ThemeContext::window_active))
    /// and are not faded again.
    pub inactive_content_opacity: Option<f32>,
    frame: FrameStyle,
    frame_maximized: FrameStyle,
    title_bar: PartStyle,
    title_bar_maximized: PartStyle,
    tools_area: PartStyle,
    title: TextStyle,
    pub(crate) caption_button: CaptionPartRules,
    pub(crate) caption_icon: CaptionIconRules,
}

impl WindowChrome {
    /// Window chrome of these styles and rule sets: `frame` and `title_bar`
    /// for a normal window, the `_maximized` ones for a maximized or
    /// full-screen window, `tools_area` in every state.
    #[allow(
        clippy::too_many_arguments,
        reason = "one style per part and window state of spec §4, and the caption rule sets"
    )]
    pub(crate) fn new(
        origin: WidgetOrigin,
        caption_layout: Option<CaptionLayout>,
        frame: PartStyle,
        frame_maximized: PartStyle,
        title_bar: PartStyle,
        title_bar_maximized: PartStyle,
        tools_area: PartStyle,
        title: TextStyle,
        caption_button: CaptionPartRules,
        caption_icon: CaptionIconRules,
    ) -> Self {
        Self {
            origin,
            caption_layout,
            tiled: None,
            fullscreen_title_bar: None,
            tools_area_placement: None,
            window_icon_rule: None,
            frame_borders: None,
            title_align: None,
            inactive_content_opacity: None,
            frame: FrameStyle::new(frame),
            frame_maximized: FrameStyle::new(frame_maximized),
            title_bar,
            title_bar_maximized,
            tools_area,
            title,
            caption_button,
            caption_icon,
        }
    }

    /// Window chrome that states nothing: no caption layout, every style
    /// empty, the caption rule sets empty over a default base.
    pub(crate) fn unstated(origin: WidgetOrigin) -> Self {
        Self::new(
            origin,
            None,
            PartStyle::default(),
            PartStyle::default(),
            PartStyle::default(),
            PartStyle::default(),
            PartStyle::default(),
            TextStyle::default(),
            RuleBuilder::new(PartStyle::default()).build(),
            RuleBuilder::new(IconStyle::default()).build(),
        )
    }

    /// Whether the chrome is the platform's own.
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.origin == WidgetOrigin::Native
    }

    /// The window frame's style in `state`. Where any edge is tiled, the
    /// corners touching a tiled edge square, or all four where
    /// [`tiled`](Self::tiled) squares every corner, only the inset shadows
    /// stay unless it keeps the shadows, and the line is its own where it
    /// states one.
    #[must_use]
    pub fn frame(&self, state: WindowState) -> PartStyle {
        let frame = if state.maximized || state.fullscreen {
            &self.frame_maximized
        } else {
            &self.frame
        };
        let mut style = frame.style.clone();
        if !state.tiled.is_empty() {
            let tiled = self.tiled.as_ref();
            style.corners = if tiled.is_some_and(|t| t.squares_every_corner) {
                Corners {
                    radius: CornerRadius::None,
                    ..style.corners
                }
            } else {
                square_tiled_corners(style.corners, state.tiled)
            };
            if !tiled.is_some_and(|t| t.keeps_shadows) {
                style.shadows = frame.inset_shadows.clone();
            }
            let covers = state.maximized || state.fullscreen;
            if let Some((line, inset)) = tiled
                .filter(|_| !covers)
                .and_then(|t| t.line.as_ref().map(|line| (line, t.line_inset)))
            {
                style.stroke = line.clone();
                style.stroke_inset = inset;
                style.stated |= PartStated::STROKE;
                if inset.is_some() {
                    style.stated |= PartStated::STROKE_INSET;
                }
            }
        }
        style
    }

    /// The title bar's style in `state`. Where any edge is tiled and
    /// [`tiled`](Self::tiled) squares every corner, its corners are square,
    /// as the frame's are. Whether a full-screen window has a title bar at
    /// all is [`fullscreen_title_bar`](Self::fullscreen_title_bar).
    #[must_use]
    pub fn title_bar(&self, state: WindowState) -> PartStyle {
        let mut style = self.title_bar_of(state).clone();
        let squares = self.tiled.as_ref().is_some_and(|t| t.squares_every_corner);
        if squares && !state.tiled.is_empty() {
            style.corners = Corners {
                radius: CornerRadius::None,
                ..style.corners
            };
        }
        style
    }

    /// The title bar's height in `state`, `title_bar(state).min_size[1]`;
    /// `None` where unstated. Whether a full-screen window has a title bar
    /// at all is [`fullscreen_title_bar`](Self::fullscreen_title_bar).
    #[must_use]
    pub fn title_bar_height(&self, state: WindowState) -> Option<f32> {
        self.title_bar_of(state).min_size[1]
    }

    /// The title's text style, the same in every state.
    #[must_use]
    pub fn title(&self, _state: WindowState) -> TextStyle {
        self.title.clone()
    }

    /// The window's own paint under its menu bar and top tool bars, the
    /// same in every state: `fill` is the block's and the bottom side of
    /// `stroke` is the line's (its paint and width). Where and when the
    /// block and the line are drawn is
    /// [`tools_area_placement`](Self::tools_area_placement)'s. A connector
    /// draws nothing of it where that is `None` (the toolkit's own window
    /// background); every preset but kde-breeze states nothing here.
    #[must_use]
    pub fn tools_area(&self, _state: WindowState) -> PartStyle {
        self.tools_area.clone()
    }

    /// The style of the caption button `kind` in `state`.
    #[must_use]
    pub fn caption_button(&self, kind: CaptionButtonKind, state: WidgetState) -> PartStyle {
        self.caption_button.eval(&caption_query(kind, state))
    }

    /// The style of the caption button `kind`'s icon in `state`. On macOS 26
    /// the three buttons' marks are clear at rest and all three show with the
    /// pointer on any one of them (macos-rows.md MAC-64.12): `state` is the
    /// one button's, and that the three show together is the connector's.
    #[must_use]
    pub fn caption_icon(&self, kind: CaptionButtonKind, state: WidgetState) -> IconStyle {
        self.caption_icon.eval(&caption_query(kind, state))
    }

    /// The chrome with `part` run on the frame's and the title bar's style
    /// in each window state and `text` on the title's (a theme patch's
    /// scales and font families, spec §6, resolution step 3); the caption
    /// rule sets are edited where they stand.
    pub(crate) fn edit_parts(
        &mut self,
        mut part: impl FnMut(&mut PartStyle),
        text: impl FnOnce(&mut TextStyle),
    ) {
        for frame in [&mut self.frame, &mut self.frame_maximized] {
            let mut style = frame.style.clone();
            part(&mut style);
            *frame = FrameStyle::new(style);
        }
        part(&mut self.title_bar);
        part(&mut self.title_bar_maximized);
        part(&mut self.tools_area);
        text(&mut self.title);
    }

    fn title_bar_of(&self, state: WindowState) -> &PartStyle {
        if state.maximized || state.fullscreen {
            &self.title_bar_maximized
        } else {
            &self.title_bar
        }
    }
}

/// The query of the caption button `kind` in `state`, every axis at its
/// default.
fn caption_query(kind: CaptionButtonKind, state: WidgetState) -> StyleQuery<CaptionButtonKind> {
    StyleQuery {
        state,
        asked: WidgetState::NONE,
        size: ControlSize::default(),
        surface: Surface::default(),
        position: GroupPosition::default(),
        orientation: Orientation::default(),
        variant: kind,
    }
}

/// `corners` with each corner that touches an edge of `tiled` square. A
/// pill's and a concentric radius have no value per corner: where any edge
/// is tiled, every corner of them is square.
fn square_tiled_corners(corners: Corners, tiled: EdgeFlags) -> Corners {
    if tiled.is_empty() {
        return corners;
    }
    let [top_left, top_right, bottom_right, bottom_left] = match corners.radius {
        CornerRadius::None => return corners,
        CornerRadius::Uniform(r) => [r; 4],
        CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        } => [top_left, top_right, bottom_right, bottom_left],
        CornerRadius::Pill | CornerRadius::Concentric { .. } => {
            return Corners {
                radius: CornerRadius::None,
                ..corners
            };
        }
    };
    let keep = |r: f32, a: EdgeFlags, b: EdgeFlags| if tiled.intersects(a | b) { 0.0 } else { r };
    Corners {
        radius: CornerRadius::PerCorner {
            top_left: keep(top_left, EdgeFlags::TOP, EdgeFlags::LEFT),
            top_right: keep(top_right, EdgeFlags::TOP, EdgeFlags::RIGHT),
            bottom_right: keep(bottom_right, EdgeFlags::BOTTOM, EdgeFlags::RIGHT),
            bottom_left: keep(bottom_left, EdgeFlags::BOTTOM, EdgeFlags::LEFT),
        },
        ..corners
    }
}

/// Its fields in order: a frame as its style (the inset shadows split off
/// it are derived), the caption rule sets as a ruled widget's parts.
#[cfg(feature = "serde")]
impl serde::Serialize for WindowChrome {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use super::serial::RulesView;
        use serde::ser::SerializeMap;

        let mut map = s.serialize_map(None)?;
        map.serialize_entry("origin", &self.origin)?;
        map.serialize_entry("caption_layout", &self.caption_layout)?;
        map.serialize_entry("tiled", &self.tiled)?;
        map.serialize_entry("fullscreen_title_bar", &self.fullscreen_title_bar)?;
        map.serialize_entry("tools_area_placement", &self.tools_area_placement)?;
        map.serialize_entry("window_icon_rule", &self.window_icon_rule)?;
        map.serialize_entry("frame_borders", &self.frame_borders)?;
        map.serialize_entry("title_align", &self.title_align)?;
        map.serialize_entry("inactive_content_opacity", &self.inactive_content_opacity)?;
        map.serialize_entry("frame", &self.frame.style)?;
        map.serialize_entry("frame_maximized", &self.frame_maximized.style)?;
        map.serialize_entry("title_bar", &self.title_bar)?;
        map.serialize_entry("title_bar_maximized", &self.title_bar_maximized)?;
        map.serialize_entry("tools_area", &self.tools_area)?;
        map.serialize_entry("title", &self.title)?;
        map.serialize_entry(
            "caption_button",
            &RulesView::new("caption_button", &self.caption_button),
        )?;
        map.serialize_entry(
            "caption_icon",
            &RulesView::new("caption_icon", &self.caption_icon),
        )?;
        map.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;
    use crate::paint::Paint;
    use crate::rules::{RuleBuilder, RuleSelector};
    use crate::style::PartStated;

    fn shadow(blur: f32, inset: bool) -> ShadowLayer {
        ShadowLayer {
            blur,
            inset,
            ..ShadowLayer::default()
        }
    }

    fn chrome() -> WindowChrome {
        let frame = PartStyle {
            corners: Corners::uniform(8.0),
            shadows: Some(Arc::from([shadow(1.0, false), shadow(2.0, true)])),
            stated: PartStated::CORNERS | PartStated::SHADOWS,
            ..PartStyle::default()
        };
        let maximized = PartStyle {
            fill: Paint::Solid(Color::WHITE),
            stated: PartStated::FILL,
            ..PartStyle::default()
        };
        let bar = |height: f32| PartStyle {
            min_size: [None, Some(height)],
            ..PartStyle::default()
        };
        let close = RuleBuilder::new(PartStyle::default())
            .rule(
                RuleSelector::on(WidgetState::HOVER).matcher(Some(CaptionButtonKind::Close)),
                [PartProp::Fill(Paint::Solid(Color::BLACK))],
            )
            .build();
        WindowChrome::new(
            WidgetOrigin::Native,
            Some(CaptionLayout::new(
                Arc::from([]),
                Arc::from([CaptionButtonKind::Close]),
            )),
            frame,
            maximized,
            bar(30.0),
            bar(24.0),
            PartStyle::default(),
            TextStyle::default(),
            close,
            RuleBuilder::new(IconStyle::default()).build(),
        )
    }

    #[test]
    fn the_frame_follows_the_window_state() {
        let chrome = chrome();
        let normal = chrome.frame(WindowState::default());
        assert_eq!(normal.corners, Corners::uniform(8.0));
        assert_eq!(normal.shadows.as_ref().map(|s| s.len()), Some(2));
        let tiled = chrome.frame(WindowState {
            tiled: EdgeFlags::LEFT,
            ..WindowState::default()
        });
        assert_eq!(
            tiled.corners.radius,
            CornerRadius::PerCorner {
                top_left: 0.0,
                top_right: 8.0,
                bottom_right: 8.0,
                bottom_left: 0.0,
            }
        );
        assert_eq!(tiled.shadows.as_deref(), Some(&[shadow(2.0, true)][..]));
        assert_eq!(tiled.stated, normal.stated);
        let maximized = WindowState {
            maximized: true,
            ..WindowState::default()
        };
        assert_eq!(chrome.frame(maximized).fill, Paint::Solid(Color::WHITE));
        assert_eq!(chrome.title_bar_height(WindowState::default()), Some(30.0));
        assert_eq!(chrome.title_bar_height(maximized), Some(24.0));
        let fullscreen = WindowState {
            fullscreen: true,
            ..WindowState::default()
        };
        assert_eq!(chrome.title_bar(fullscreen).min_size[1], Some(24.0));
    }

    #[test]
    fn a_tiled_frame_keeps_its_outer_shadows_where_the_chrome_says_so() {
        let tiled = WindowState {
            tiled: EdgeFlags::LEFT,
            ..WindowState::default()
        };
        let mut chrome = chrome();
        assert_eq!(chrome.tiled, None);
        for stated in [None, Some(TiledFrame::new(false, false))] {
            chrome.tiled = stated.clone();
            assert_eq!(
                chrome.frame(tiled).shadows.as_deref(),
                Some(&[shadow(2.0, true)][..]),
                "{stated:?}"
            );
        }
        chrome.tiled = Some(TiledFrame::new(true, false));
        let frame = chrome.frame(tiled);
        assert_eq!(frame.shadows, chrome.frame(WindowState::default()).shadows);
        assert_eq!(
            frame.corners.radius,
            CornerRadius::PerCorner {
                top_left: 0.0,
                top_right: 8.0,
                bottom_right: 8.0,
                bottom_left: 0.0,
            }
        );
    }

    /// The line a tiled frame states, its place with it; without it the tiled frame would keep the
    /// normal frame's line, as it does where the chrome states none.
    #[test]
    fn a_tiled_frame_has_a_line_of_its_own_where_the_chrome_says_so() {
        let tiled = WindowState {
            tiled: EdgeFlags::LEFT,
            ..WindowState::default()
        };
        let normal = Stroke::uniform(1.0, Color::BLACK);
        let mut chrome = chrome();
        chrome.edit_parts(
            |part| {
                part.stroke = normal.clone();
                part.stated |= PartStated::STROKE;
            },
            |_| {},
        );
        chrome.tiled = Some(TiledFrame::new(false, true));
        let frame = chrome.frame(tiled);
        assert_eq!((frame.stroke, frame.stroke_inset), (normal.clone(), None));
        let round = Stroke::uniform(2.0, Color::WHITE);
        for (line, inset) in [
            (round, Some(-1.0)),
            (Stroke::uniform(3.0, Color::WHITE), None),
            (Stroke::None, None),
        ] {
            let mut stated = TiledFrame::new(false, true);
            stated.line = Some(line.clone());
            stated.line_inset = inset;
            chrome.tiled = Some(stated);
            let frame = chrome.frame(tiled);
            assert_eq!((&frame.stroke, frame.stroke_inset), (&line, inset));
            assert!(frame.stated.contains(PartStated::STROKE));
            assert_eq!(
                frame.stated.contains(PartStated::STROKE_INSET),
                inset.is_some()
            );
            assert_eq!(chrome.frame(WindowState::default()).stroke, normal);
            let maximized = WindowState {
                maximized: true,
                ..tiled
            };
            assert_eq!(
                chrome.frame(maximized).stroke,
                chrome.frame_maximized.style.stroke
            );
        }
    }

    #[test]
    fn a_tiled_frame_squares_every_corner_where_the_chrome_says_so() {
        let mut chrome = chrome();
        chrome.tiled = Some(TiledFrame::new(true, true));
        for edges in [EdgeFlags::LEFT, EdgeFlags::LEFT | EdgeFlags::TOP] {
            let frame = chrome.frame(WindowState {
                tiled: edges,
                ..WindowState::default()
            });
            assert_eq!(frame.corners.radius, CornerRadius::None, "{edges:?}");
            assert_eq!(
                frame.shadows,
                chrome.frame(WindowState::default()).shadows,
                "{edges:?}"
            );
        }
        assert_eq!(
            chrome.frame(WindowState::default()).corners,
            Corners::uniform(8.0)
        );
    }

    #[test]
    fn a_tiled_title_bar_squares_every_corner_where_the_chrome_says_so() {
        let mut chrome = chrome();
        chrome.title_bar.corners = Corners::uniform(6.0);
        let tiled = WindowState {
            tiled: EdgeFlags::LEFT,
            ..WindowState::default()
        };
        for stated in [None, Some(TiledFrame::new(true, false))] {
            chrome.tiled = stated.clone();
            assert_eq!(
                chrome.title_bar(tiled).corners,
                Corners::uniform(6.0),
                "{stated:?}"
            );
        }
        chrome.tiled = Some(TiledFrame::new(true, true));
        let bar = chrome.title_bar(tiled);
        assert_eq!(bar.corners.radius, CornerRadius::None);
        assert_eq!(bar.min_size, [None, Some(30.0)]);
        assert_eq!(
            chrome.title_bar(WindowState::default()).corners,
            Corners::uniform(6.0)
        );
    }

    #[test]
    fn a_pill_or_concentric_frame_is_square_where_an_edge_is_tiled() {
        for corners in [
            Corners::pill(),
            Corners {
                radius: CornerRadius::Concentric {
                    inset: 2.0,
                    min_radius: 1.0,
                },
                ..Corners::default()
            },
        ] {
            assert_eq!(square_tiled_corners(corners, EdgeFlags::NONE), corners);
            assert_eq!(
                square_tiled_corners(corners, EdgeFlags::TOP).radius,
                CornerRadius::None
            );
        }
    }

    #[test]
    fn caption_buttons_are_queried_by_kind() {
        let chrome = chrome();
        let hover = WidgetState::HOVER;
        assert_eq!(
            chrome.caption_button(CaptionButtonKind::Close, hover).fill,
            Paint::Solid(Color::BLACK)
        );
        assert!(
            chrome
                .caption_button(CaptionButtonKind::Minimize, hover)
                .stated
                .is_empty()
        );
        assert!(chrome.is_native());
    }

    #[test]
    fn bit_operators_and_not_masking() {
        let tb = EdgeFlags::TOP | EdgeFlags::BOTTOM;
        assert!(tb.contains(EdgeFlags::TOP));
        assert!(!tb.contains(EdgeFlags::LEFT));
        assert!(tb.intersects(EdgeFlags::TOP | EdgeFlags::LEFT));
        assert_eq!(tb & EdgeFlags::TOP, EdgeFlags::TOP);
        assert_eq!(!tb, EdgeFlags::RIGHT | EdgeFlags::LEFT);
        assert_eq!((!tb).bits(), 0b1010);
        assert_eq!(!EdgeFlags::NONE, EdgeFlags::ALL);
        assert_eq!(!EdgeFlags::ALL, EdgeFlags::NONE);
        assert_eq!(EdgeFlags::from_bits_truncate(0xFF), EdgeFlags::ALL);
        assert_eq!(
            EdgeFlags::TOP | EdgeFlags::RIGHT | EdgeFlags::BOTTOM | EdgeFlags::LEFT,
            EdgeFlags::ALL
        );
        let mut m = EdgeFlags::NONE;
        m |= EdgeFlags::LEFT;
        m |= EdgeFlags::TOP;
        m &= !EdgeFlags::TOP;
        assert_eq!(m, EdgeFlags::LEFT);
        assert!(EdgeFlags::default().is_empty());
        assert_eq!(EdgeFlags::ALL.difference(tb), !tb);
    }

    /// kde-more.md K950 and K951: the line under a 30-high menu bar alone on row 30, at a 42-high
    /// tool bar's last row 41, under both on 71, and with neither no block (the line on row 0).
    #[test]
    fn the_qt_main_window_s_foot_row_stands_as_k950_read() {
        let placement = ToolsAreaPlacement::QtMainWindow;
        assert_eq!(placement.foot_row(Some(30.0), None), Some(30.0));
        assert_eq!(placement.foot_row(None, Some(42.0)), Some(41.0));
        assert_eq!(placement.foot_row(Some(30.0), Some(42.0)), Some(71.0));
        assert_eq!(placement.foot_row(None, None), None);
        // K950 (as amended), K951, K1016: the line's device rows at 1, 1.25, 1.5 and 2, a menu bar
        // 30 high, a tool bar 42, both; none measured elsewhere
        let rows = |foot, scale| placement.line_device_rows(foot, scale);
        assert_eq!(rows(Some(30.0), 2.0), Some([59.0, 60.0]));
        assert_eq!(rows(Some(41.0), 2.0), Some([81.0, 82.0]));
        assert_eq!(rows(None, 2.0), Some([0.0, 1.0]));
        assert_eq!(rows(Some(30.0), 1.0), Some([30.0, 30.0]));
        assert_eq!(rows(None, 1.0), Some([0.0, 0.0]));
        assert_eq!(rows(Some(30.0), 1.25), Some([37.0, 37.0]));
        assert_eq!(rows(Some(41.0), 1.25), Some([51.0, 51.0]));
        assert_eq!(rows(Some(71.0), 1.25), Some([88.0, 88.0]));
        assert_eq!(rows(None, 1.25), Some([0.0, 0.0]));
        assert_eq!(rows(Some(30.0), 1.5), Some([44.0, 45.0]));
        assert_eq!(rows(Some(41.0), 1.5), Some([61.0, 61.0]));
        assert_eq!(rows(Some(71.0), 1.5), Some([106.0, 106.0]));
        assert_eq!(rows(None, 1.5), Some([0.0, 0.0]));
        assert_eq!(rows(None, 1.75), None);
        assert_eq!(rows(Some(30.0), 3.0), None);
    }

    /// A bar 0 high or less, or of no number, is no bar.
    #[test]
    fn a_bar_of_no_height_is_no_bar_for_the_foot_row() {
        let placement = ToolsAreaPlacement::QtMainWindow;
        for none in [0.0, -1.0, f32::NAN] {
            assert_eq!(
                placement.foot_row(Some(30.0), Some(none)),
                Some(30.0),
                "{none}"
            );
            assert_eq!(
                placement.foot_row(Some(none), Some(42.0)),
                Some(41.0),
                "{none}"
            );
            assert_eq!(placement.foot_row(Some(none), Some(none)), None, "{none}");
            assert_eq!(placement.foot_row(Some(none), None), None, "{none}");
        }
    }

    #[test]
    fn caption_layout_constructor() {
        let layout = CaptionLayout::new(
            Arc::from([CaptionButtonKind::Close]),
            Arc::from([CaptionButtonKind::Minimize, CaptionButtonKind::Maximize]),
        );
        assert_eq!(&*layout.leading, &[CaptionButtonKind::Close]);
        assert_eq!(
            &*layout.trailing,
            &[CaptionButtonKind::Minimize, CaptionButtonKind::Maximize]
        );
    }
}
