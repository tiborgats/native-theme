//! One part's style laid over another's: each property the upper one states
//! replaces the lower one's, every other one stays (`dialog.button` over
//! `button.body`, `calendar.day` over `list.highlight`).

use native_theme::{IconStated, IconStyle, PartStated, PartStyle, TextStated, TextStyle};

/// `under` with each property `over` states in its place. What `over` states
/// in every state counts as a state's own there
/// ([`PartStyle::from_state`]), so no look of the toolkit's for one state
/// takes its place.
pub(super) fn part(mut under: PartStyle, over: &PartStyle) -> PartStyle {
    let states = |bit| over.stated.contains(bit);
    if states(PartStated::FILL) {
        under.fill = over.fill.clone();
    }
    if states(PartStated::STROKE) {
        under.stroke = over.stroke.clone();
    }
    if states(PartStated::CORNERS) {
        under.corners = over.corners;
    }
    if states(PartStated::SHADOWS) {
        under.shadows = over.shadows.clone();
    }
    if states(PartStated::OPACITY) {
        under.opacity = over.opacity;
    }
    if states(PartStated::TRANSFORM) {
        under.transform = over.transform;
    }
    if states(PartStated::PADDING_TOP) {
        under.padding.top = over.padding.top;
    }
    if states(PartStated::PADDING_RIGHT) {
        under.padding.right = over.padding.right;
    }
    if states(PartStated::PADDING_BOTTOM) {
        under.padding.bottom = over.padding.bottom;
    }
    if states(PartStated::PADDING_LEFT) {
        under.padding.left = over.padding.left;
    }
    if states(PartStated::MARGIN_TOP) {
        under.margin.top = over.margin.top;
    }
    if states(PartStated::MARGIN_RIGHT) {
        under.margin.right = over.margin.right;
    }
    if states(PartStated::MARGIN_BOTTOM) {
        under.margin.bottom = over.margin.bottom;
    }
    if states(PartStated::MARGIN_LEFT) {
        under.margin.left = over.margin.left;
    }
    if states(PartStated::FOCUS) {
        under.focus = over.focus.clone();
    }
    if states(PartStated::RIPPLE) {
        under.ripple = over.ripple.clone();
    }
    if states(PartStated::TRANSITION) {
        under.transition = over.transition;
    }
    if states(PartStated::FADES) {
        under.fades = over.fades.clone();
    }
    if states(PartStated::STROKE_INSET) {
        under.stroke_inset = over.stroke_inset;
    }
    if states(PartStated::CLIP) {
        under.clip = over.clip;
    }
    if states(PartStated::CURSOR) {
        under.cursor = over.cursor;
    }
    let [least, greatest] = [over.min_size, over.max_size];
    under.min_size = either(least, under.min_size);
    under.max_size = either(greatest, under.max_size);
    under.stated |= over.stated;
    under.from_state |= over.stated | over.from_state;
    under
}

/// Each of `over`'s two sizes, `under`'s where it states none.
fn either(over: [Option<f32>; 2], under: [Option<f32>; 2]) -> [Option<f32>; 2] {
    let ([over_w, over_h], [under_w, under_h]) = (over, under);
    [over_w.or(under_w), over_h.or(under_h)]
}

/// [`part`] of a text. The measures of a face and a size
/// ([`TextStyle::defined_size`], [`TextStyle::centre_baseline`],
/// [`TextStyle::line_gap`]) go with them.
pub(super) fn text(mut under: TextStyle, over: &TextStyle) -> TextStyle {
    let states = |bit| over.stated.contains(bit);
    let face = TextStated::FAMILY
        | TextStated::SIZE_PX
        | TextStated::WEIGHT
        | TextStated::STYLE
        | TextStated::WIDTH;
    if over.stated.intersects(face) {
        under.centre_baseline = over.centre_baseline;
        under.line_gap = over.line_gap;
    }
    if states(TextStated::FAMILY) {
        under.family = over.family.clone();
    }
    if states(TextStated::COLOR) {
        under.color = over.color;
    }
    if states(TextStated::SIZE_PX) {
        under.size_px = over.size_px;
        under.defined_size = over.defined_size;
    }
    if states(TextStated::WEIGHT) {
        under.weight = over.weight;
    }
    if states(TextStated::STYLE) {
        under.style = over.style;
    }
    if states(TextStated::WIDTH) {
        under.width = over.width;
    }
    if states(TextStated::LINE_HEIGHT) {
        under.line_height = over.line_height;
    }
    if states(TextStated::LETTER_SPACING) {
        under.letter_spacing = over.letter_spacing;
    }
    if states(TextStated::OPTICAL_SIZE) {
        under.optical_size = over.optical_size;
    }
    if states(TextStated::DECORATION) {
        under.decoration = over.decoration;
    }
    if states(TextStated::BLEND_MODE) {
        under.blend_mode = over.blend_mode;
    }
    under.stated |= over.stated;
    under.from_state |= over.stated | over.from_state;
    under
}

/// A mark of a row, `own` with the size and the stroke width of `check`, the
/// check box's mark, where it states none, and the row's text colour,
/// `text`'s, where it states no colour: never the check box's, which is made
/// for the box's fill (`menu.check`, `combo_box.item_check`).
pub(super) fn mark(mut own: IconStyle, check: &IconStyle, text: &TextStyle) -> IconStyle {
    if !own.stated.contains(IconStated::SIZE) && check.stated.contains(IconStated::SIZE) {
        own.size = check.size;
        own.stated |= IconStated::SIZE;
    }
    if !own.stated.contains(IconStated::STROKE_WIDTH)
        && check.stated.contains(IconStated::STROKE_WIDTH)
    {
        own.stroke_width = check.stroke_width;
        own.stated |= IconStated::STROKE_WIDTH;
    }
    if !own.stated.contains(IconStated::COLOR) && text.stated.contains(TextStated::COLOR) {
        own.color = text.color;
        own.stated |= IconStated::COLOR;
    }
    own
}

#[cfg(test)]
mod tests {
    use native_theme::{Color, Corners, Paint, Preset, Theme, ThemeContext, WidgetState};

    use super::*;

    /// What the upper part states is its own, side by side and dimension by
    /// dimension; the rest stays the lower one's. Without one of the
    /// branches that property stays the lower one's too.
    #[test]
    fn what_a_part_states_replaces_the_one_under_it() {
        let r = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        let under = r.button.body(WidgetState::NONE);
        assert_eq!(part(under.clone(), &PartStyle::default()), under);

        let mut over = PartStyle::default();
        let red = Color::rgb(1.0, 0.0, 0.0);
        over.fill = Paint::Solid(red);
        over.corners = Corners::NONE;
        over.padding.left = 3.0;
        over.min_size = [None, Some(44.0)];
        over.stated = PartStated::FILL | PartStated::CORNERS | PartStated::PADDING_LEFT;
        let got = part(under.clone(), &over);
        assert_eq!(got.fill, Paint::Solid(red));
        assert_eq!(got.corners, Corners::NONE);
        assert_eq!(
            (got.padding.left, got.padding.right),
            (3.0, under.padding.right)
        );
        assert_eq!(got.min_size, [under.min_size[0], Some(44.0)]);
        assert_eq!(got.stroke, under.stroke);
        assert!(got.from_state.contains(PartStated::FILL));
    }

    /// A mark without a colour takes the row's text's and never the check
    /// box's, its size and stroke the check box's; each its own where it
    /// states one.
    #[test]
    fn a_rows_mark_takes_the_texts_colour_and_the_check_boxs_size() {
        let (red, blue) = (Color::rgb(1.0, 0.0, 0.0), Color::rgb(0.0, 0.0, 1.0));
        let mut check = IconStyle::default();
        (check.size, check.stroke_width, check.color) = (14.0, Some(2.0), red);
        check.stated = IconStated::SIZE | IconStated::STROKE_WIDTH | IconStated::COLOR;
        let mut text = TextStyle::default();
        text.color = blue;
        text.stated = TextStated::COLOR;

        let got = mark(IconStyle::default(), &check, &text);
        assert_eq!(
            (got.size, got.stroke_width, got.color),
            (14.0, Some(2.0), blue)
        );
        let mut own = IconStyle::default();
        (own.size, own.stroke_width, own.color) = (9.0, Some(0.85), red);
        own.stated = check.stated;
        let got = mark(own, &check, &text);
        assert_eq!(
            (got.size, got.stroke_width, got.color),
            (9.0, Some(0.85), red)
        );
    }
}
