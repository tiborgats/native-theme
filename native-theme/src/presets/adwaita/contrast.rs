//! What libadwaita draws otherwise under high contrast (`Contrast::High`):
//! the alphas of the text's colour that grow, and the lines that come or
//! change (gnome.md 1.37, E29; gnome-rows.md GN-4, GN-46, GN-64, measured).
//! Each alpha is of the scheme's text, a palette's where one is laid.

use super::{
    BORDER_OPACITY, BORDER_OPACITY_HIGH, BUTTON_ALPHA, DIM_OPACITY, LIST_HEADER_ALPHA,
    LIST_SORT_ARROW_ALPHA, MENU_SUBMENU_ARROW_ALPHA, SCROLLBAR_THUMB_ALPHA,
    SCROLLBAR_THUMB_HOVER_ALPHA, SCROLLBAR_THUMB_PRESSED_ALPHA, SchemeColors, TROUGH_ALPHA,
    TROUGH_HOVER_ALPHA, TROUGH_PRESSED_ALPHA, lay_text_layers_over, layer_of, srgb8,
};
use crate::color::Color;
use crate::geometry::{Edges, ShadowLayer};

/// The width of the line high contrast draws inside a control's edge, which
/// takes no room there: libadwaita's is an inset shadow.
// gnome.md 1.37, E29; gnome-rows.md GN-4 (measured): 1 px
pub(super) const CONTROL_LINE_WIDTH: f32 = 1.0;

/// What changes with the contrast: alphas of the text's colour, and two
/// lines in a colour of their own.
#[derive(Clone, Copy)]
pub(super) struct ContrastValues {
    /// libadwaita's `$border_color`: a separator, a frame, the outline of an
    /// unchecked check.
    pub(super) border: f32,
    /// The line inside a control's edge and round a card and a popover;
    /// `None`, the control has none and the two their own faint outline.
    pub(super) control_line: Option<f32>,
    /// The outline of an unchecked check under the pointer.
    pub(super) check_outline_hover: f32,
    /// The fill of an unchecked check pressed.
    pub(super) check_pressed: f32,
    /// The groove of a slider and of a progress bar, and the off switch's
    /// track: at rest, hovered and, the switch's, pressed.
    pub(super) trough: f32,
    pub(super) trough_hover: f32,
    pub(super) trough_pressed: f32,
    /// A scroll bar's handle at rest, hovered and pressed.
    pub(super) scroll_thumb: f32,
    pub(super) scroll_thumb_hover: f32,
    pub(super) scroll_thumb_pressed: f32,
    /// A column title at rest, and its sort arrow.
    pub(super) list_header: f32,
    pub(super) sort_arrow: f32,
    /// Dimmed text, icons and ticks.
    pub(super) dim: f32,
    /// A menu item's arrow to its submenu.
    pub(super) submenu_arrow: f32,
    /// The line before each of a number field's two buttons.
    pub(super) step_line: f32,
    /// The line round a slider's handle and the one round a window and a
    /// dialog; `None`, the one among their shadows.
    pub(super) slider_outline: Option<Color>,
    pub(super) window_outline: Option<Color>,
}

impl ContrastValues {
    /// The values of `Contrast::Normal`, each cited at its constant.
    pub(super) const NORMAL: Self = Self {
        border: BORDER_OPACITY,
        control_line: None,
        check_outline_hover: TROUGH_HOVER_ALPHA,
        check_pressed: TROUGH_PRESSED_ALPHA,
        trough: TROUGH_ALPHA,
        trough_hover: TROUGH_HOVER_ALPHA,
        trough_pressed: TROUGH_PRESSED_ALPHA,
        scroll_thumb: SCROLLBAR_THUMB_ALPHA,
        scroll_thumb_hover: SCROLLBAR_THUMB_HOVER_ALPHA,
        scroll_thumb_pressed: SCROLLBAR_THUMB_PRESSED_ALPHA,
        list_header: LIST_HEADER_ALPHA,
        sort_arrow: LIST_SORT_ARROW_ALPHA,
        dim: DIM_OPACITY,
        submenu_arrow: MENU_SUBMENU_ARROW_ALPHA,
        step_line: BUTTON_ALPHA,
        slider_outline: None,
        window_outline: None,
    };

    /// The values of `Contrast::High`.
    // gnome.md 1.37 (_colors.scss:284-286, :304, :310, :323-328, _checks.scss:29-48,
    // _scrolling.scss:25-31, _scale.scss:6-9, :33-35, _window.scss:12-17, _column-view.scss:32-34 at
    // libadwaita 1.10.0) and E29; gnome-rows.md GN-4 and the sheet's `_hc_` dumps (measured): the
    // off check hovered #0000067a / #ffffff99 and pressed the same as a fill, the grooves #0000063d
    // / #ffffff4d, hovered #00000652 / #ffffff66, the switch pressed 50 %, the handle 40, 60 and
    // 100 %, a column title 60 %, the slider's handle #00000659; GN-64 (measured): the window's and
    // the dialog's outline #000000cc; GN-88.1, GN-88.2 (measured): the sort arrow 36 %, a submenu's
    // arrow 80 %
    pub(super) const HIGH: Self = Self {
        border: BORDER_OPACITY_HIGH,
        control_line: Some(BORDER_OPACITY_HIGH),
        check_outline_hover: 0.6,
        check_pressed: 0.6,
        trough: 0.3,
        trough_hover: 0.4,
        trough_pressed: 0.5,
        scroll_thumb: 0.4,
        scroll_thumb_hover: 0.6,
        scroll_thumb_pressed: 1.0,
        list_header: 0.6,
        sort_arrow: 0.36,
        dim: 0.9,
        submenu_arrow: 0.8,
        step_line: BORDER_OPACITY_HIGH,
        slider_outline: Some(srgb8(0x0000_0659)),
        window_outline: Some(srgb8(0x0000_00cc)),
    };
}

/// The line inside a window's and a dialog's edge under high contrast, in
/// both schemes.
// gnome.md 1.37 (_window.scss:12-17 at libadwaita 1.10.0); gnome-rows.md GN-64 (measured): white at
// 30 %
const WINDOW_INNER_LINE_HIGH: Color = srgb8(0xffff_ff4d);

/// Lays `Contrast::High` over the scheme's colours `c`: its alphas and lines
/// ([`ContrastValues::HIGH`]), the layers of the text made with them
/// ([`lay_text_layers_over`]), the default border colour, the text at
/// [`BORDER_OPACITY_HIGH`], translucent, as libadwaita's `$border_color` at
/// `--border-opacity` 50 % draws it (gnome-black-box.md GN-46's
/// high-contrast dumps), the muted text, and the line inside a window's and a
/// dialog's edge. The side bar's edge keeps its own colour: gnome.md 3.22
/// gives it one, 1.37 does not list it.
pub(super) fn lay_high_contrast_over(c: &mut SchemeColors) {
    c.contrast = ContrastValues::HIGH;
    // `separator.line_color`, `checkbox.unchecked_border_color`, `splitter.handle`, `menu.separator`
    // under high contrast: gnome-black-box.md GN-46's high-contrast dumps
    // (`out/sheet/run{1,2}/{light,dark}_hc_t1/`, both runs alike): `frame__rest` (a GtkFrame's 1 px
    // border), `notebook__rest` (the notebook's frame), `listbox_boxed__rest` (the boxed list's
    // 1 px outline and the line under a row), `columnview__separators` (the lines between rows and
    // columns), `separator__rest`, `paned__rest`, `menubar__rest` (the bar's bottom line),
    // `menu__open@popup0` (the separators), `check_off__rest` and `radio_off__rest` (the outline)
    // all draw rgba(0,0,6,0.4) light and rgba(255,255,255,0.5) dark, the window text
    // (rgba(0,0,6,0.8), #ffffff) at 50 %, where at normal contrast the GtkFrame, the notebook, the
    // separators and the outlines draw rgba(0,0,6,0.12) / rgba(255,255,255,0.15); `frame__rest`'s
    // PNG reads #969699 light over #fafafb and #919193 dark over #222226, the layer laid over the
    // window
    lay_text_layers_over(c);
    c.window_border = layer_of(c.window_foreground, c.contrast.border);
    // `defaults.muted_color`: gnome.md 1.37: --dim-opacity 90 % (_colors.scss:323-328 at libadwaita
    // 1.10.0); gnome-rows.md GN-4 (measured)
    c.window_foreground_muted = layer_of(c.window_foreground, c.contrast.dim);
    c.window_inner_line = WINDOW_INNER_LINE_HIGH;
}

impl SchemeColors {
    /// The colour of the line inside a control's edge and round a card and a
    /// popover, where the contrast draws one.
    pub(super) fn control_line(&self) -> Option<Color> {
        self.contrast
            .control_line
            .map(|alpha| layer_of(self.window_foreground, alpha))
    }

    /// `padding` of a part with a line inside its edge, each side less the
    /// line's width, so that the part keeps its size. A side with no padding
    /// has none to give and stays at 0: the two parts' ends are alike, so the
    /// content stays in the middle, and the least height holds the size.
    pub(super) fn beside_control_line(&self, padding: Edges) -> Edges {
        if self.contrast.control_line.is_none() {
            return padding;
        }
        let beside = |side: f32| (side - CONTROL_LINE_WIDTH).max(0.0);
        Edges::new(
            beside(padding.top),
            beside(padding.right),
            beside(padding.bottom),
            beside(padding.left),
        )
    }
}

/// `layers` with the outline among them, the one with no blur, in `outline`
/// where given.
pub(super) fn outlined<const N: usize>(
    layers: [ShadowLayer; N],
    outline: Option<Color>,
) -> [ShadowLayer; N] {
    let Some(color) = outline else {
        return layers;
    };
    layers.map(|layer| {
        if layer.blur == 0.0 {
            ShadowLayer { color, ..layer }
        } else {
            layer
        }
    })
}
