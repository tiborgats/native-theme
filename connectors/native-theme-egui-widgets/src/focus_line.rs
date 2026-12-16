//! A part's focus shown as a line under its label (`FocusKind::Underline`), which the
//! connector's ring does not draw: the expander's under its title, a check box's and a radio
//! button's under their labels.

use native_theme_egui::native_theme::{
    PartStated, PartStyle, ResolvedTheme, TextStated, TextStyle, WidgetState,
};
use native_theme_egui::{FlagFades, egui, focus_underline_of, focus_underline_rect, padding_of};

/// The box of the label `text` laid out as `at`, as the line lies under it: as high as the
/// label's stated line where `at` is one row, each edge moved outward to a whole logical pixel.
pub(crate) fn text_box(text: &TextStyle, at: egui::Rect, one_row: bool) -> egui::Rect {
    let height = if one_row && text.stated.contains(TextStated::LINE_HEIGHT) {
        text.line_height
    } else {
        at.height()
    };
    let line = egui::Rect::from_center_size(at.center(), egui::vec2(at.width(), height));
    egui::Rect::from_min_max(line.min.floor(), line.max.ceil())
}

/// The box of a check box or radio button the line is cut to: the widget's `rect` and its label's
/// box `text` with the padding `container` states above and below it, for which egui's widgets
/// hold no room.
pub(crate) fn control_box(container: &PartStyle, text: egui::Rect, rect: egui::Rect) -> egui::Rect {
    let [top, _, bottom, _] = padding_of(container).map(Option::unwrap_or_default);
    let held = egui::Rect::from_x_y_ranges(
        text.x_range(),
        text.top() - top.max(0.0)..=text.bottom() + bottom.max(0.0),
    );
    rect.union(held)
}

/// The focus line of the widget `id` of the theme `r` at `state`, under its label's box `text`
/// and cut to the widget's `rect`: the one `part` states at a state with the focus
/// ([`focus_underline_of`]), changing by the fades `part` states at its base ([`FlagFades`]);
/// `None` where nothing of it is seen.
///
/// Call it once per pass for an `id`, in every pass the widget is drawn in.
pub(crate) fn shape(
    ui: &egui::Ui,
    id: egui::Id,
    r: &ResolvedTheme,
    part: impl Fn(WidgetState) -> PartStyle,
    state: WidgetState,
    (text, rect): (egui::Rect, egui::Rect),
) -> Option<egui::Shape> {
    let rest = part(WidgetState::NONE);
    let fades = rest.stated_fades().unwrap_or_default();
    let fades = FlagFades::of(ui.ctx(), (id.with("focus_line"), None), r, fades, state);
    let color = fades.color(PartStated::FOCUS, |state| {
        let by_key = state.contains(WidgetState::FOCUS_VISIBLE);
        let line = (by_key || state.contains(WidgetState::FOCUSED))
            .then(|| focus_underline_of(&part(state)))
            .flatten()
            .filter(|line| by_key || !line.keyboard_only);
        Some(line.map_or(egui::Color32::TRANSPARENT, |line| line.color))
    })?;
    if color == egui::Color32::TRANSPARENT {
        return None;
    }
    let focused = state | WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
    let line = focus_underline_of(&part(focused))?;
    let rect = focus_underline_rect(text, &line, rect, ui.pixels_per_point())?;
    Some(egui::Shape::rect_filled(
        rect,
        egui::CornerRadius::ZERO,
        color,
    ))
}
