//! The functions the per-widget builders of [`crate::next::geometry`] hand
//! the theme's values to: each takes the values it is made of, read from a
//! resolved theme by [`crate::next`], and returns the refinement or the size
//! the builder of its name returns. The rules they follow are
//! [`crate::next::geometry`]'s module doc's.
//!
//! Upstream citations in this module are verified against gpui-component 0.9.1,
//! gpui-base 0.9.1 and gpui-pre 0.3.12, but where one names its version.

use gpui::{BoxShadow, FontWeight, Hsla, Pixels, StyleRefinement, Styled, px, relative};
use gpui_component::Size;

/// A CSS weight (100–900) as GPUI's `FontWeight`.
pub(crate) fn css_weight(weight: u16) -> FontWeight {
    FontWeight(f32::from(weight))
}

/// A font as the builders set it, read from the 0.8.0 model by the
/// connector's `next` module: the family as the theme states it, the size
/// already scaled by the text-scaling factor, the CSS weight, the slant and
/// the colour.
pub(crate) struct Font<'a> {
    pub(crate) family: &'a std::sync::Arc<str>,
    pub(crate) size: f32,
    pub(crate) weight: u16,
    pub(crate) style: gpui::FontStyle,
    pub(crate) color: Hsla,
}

/// Family, text size, weight and style of a [`Font`], at the platform's line
/// height `line_height`.
///
/// The family goes through [`crate::font_family`], the path the installed
/// theme's own `font_family` takes, so a widget whose font is the window's
/// gets the very family the window cascades; a family of its own arrives in
/// its place.
///
/// The line height goes wherever a text size does: gpui's own default is the
/// golden ratio (gpui-pre `src/style.rs:494`), which upstream leaves in place
/// on most text it sets (`src/tooltip.rs:114-137`, `src/status_bar.rs:86-96`)
/// and replaces with `relative(1.25)` on a dialog title before the caller's
/// refinement (`src/dialog/title.rs:44` → `:45`), so wrapped text would
/// otherwise be spaced by a metric of gpui's or upstream's own.
pub(crate) fn text(r: StyleRefinement, font: &Font<'_>, line_height: f32) -> StyleRefinement {
    let mut r = line_height_of(r.text_size(px(font.size)), line_height)
        .font_family(crate::font_family(font.family))
        .font_weight(css_weight(font.weight));
    r.text_style().font_style = Some(font.style);
    r
}

/// The platform's line height `line_height` alone: [`text`]'s, for the
/// builders that set a control's line height and no text size,
/// [`crate::next::geometry::button`], [`crate::next::geometry::input_height`]
/// and [`crate::next::geometry::editor`].
pub(crate) fn line_height_of(r: StyleRefinement, line_height: f32) -> StyleRefinement {
    r.line_height(relative(line_height))
}

/// Family, text size, weight, style and colour of a [`Font`], at the line
/// height `line_height`.
///
/// For the widgets upstream labels with a token of its own *before* applying
/// the caller's refinement, on the very element the refinement lands on, and
/// whose state colours (disabled, muted) still win because upstream sets them
/// after it or on a child: there the refinement is the only carrier the
/// platform's own text colour has, because no `ThemeColor` field maps to it
/// and upstream's token would otherwise stand. Every other widget takes
/// [`text`], so a builder never hands an element a colour upstream did
/// not leave a place for, and never displaces a disabled colour.
pub(crate) fn coloured_text(
    r: StyleRefinement,
    font: &Font<'_>,
    line_height: f32,
) -> StyleRefinement {
    text(r, font, line_height).text_color(font.color)
}

/// Each side the theme states of the four sides top, right, bottom, left,
/// and no other: an unstated side leaves the receiving widget's own padding
/// in place.
pub(crate) fn padding(
    r: StyleRefinement,
    [top, right, bottom, left]: [Option<f32>; 4],
) -> StyleRefinement {
    let r = match top {
        Some(v) => r.pt(px(v)),
        None => r,
    };
    let r = match right {
        Some(v) => r.pr(px(v)),
        None => r,
    };
    let r = match bottom {
        Some(v) => r.pb(px(v)),
        None => r,
    };
    match left {
        Some(v) => r.pl(px(v)),
        None => r,
    }
}

/// The control-height rule ([`crate::next::geometry`]'s module doc, rationale
/// §5 point 3).
///
/// The platform's line height is the control's line height, which
/// [`text`] sets, or [`line_height_of`] where no text size is: each
/// receiving widget takes the refinement after its own line height
/// (`button/button.rs:763` → `:764`, `input/input.rs:788` → `:808`) or sets
/// none (`list/list_item.rs:198-209`, `select.rs:569-580`,
/// `combobox.rs:999-1016`), so the platform's wins. `stated` is the control's
/// height at a text-scaling factor of 1 or less; above 1 it is its minimum
/// and the height is automatic, so layout grows the control around its drawn
/// text and padding. Without a stated height the control keeps the toolkit's
/// own height. `text_scale` is the text-scaling factor.
pub(crate) fn height_rule(
    r: StyleRefinement,
    stated: Option<f32>,
    text_scale: f32,
) -> StyleRefinement {
    let Some(stated) = stated else {
        return r;
    };
    if text_scale <= 1.0 {
        r.h(px(stated))
    } else {
        r.min_h(px(stated)).h_auto()
    }
}

/// The theme's values [`crate::next::geometry::button`] is made of.
pub(crate) struct ButtonFrame {
    pub(crate) line_height: f32,
    pub(crate) text_scale: f32,
    pub(crate) min_width: f32,
    /// The stated height, `None` where the theme states none.
    pub(crate) min_height: Option<f32>,
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) radius: f32,
    pub(crate) border_width: f32,
    pub(crate) border_color: Hsla,
    pub(crate) weight: u16,
}

/// [`crate::next::geometry::button`] of `b`. Where the theme states no height
/// but states a vertical padding side, the height is automatic, so layout
/// grows the button around its label's line, that padding and its border:
/// upstream fixes a `Size::Medium` Button's height (`h_8`, button/button.rs,
/// `RenderOnce for Button`) and pads it at the sides alone (`px_2p5`), so a
/// stated top or bottom padding would lie inside upstream's height and not be
/// drawn.
pub(crate) fn button_from(b: &ButtonFrame) -> StyleRefinement {
    let r = height_rule(
        line_height_of(StyleRefinement::default(), b.line_height),
        b.min_height,
        b.text_scale,
    );
    let [top, _, bottom, _] = b.padding;
    let r = if b.min_height.is_none() && (top.is_some() || bottom.is_some()) {
        r.h_auto()
    } else {
        r
    };
    padding(r.min_w(px(b.min_width)), b.padding)
        .rounded(px(b.radius))
        .border(px(b.border_width))
        .border_color(b.border_color)
        // The weight, and deliberately not the size. This refinement lands on
        // the button's outer element (`button/button.rs:764`), and GPUI
        // cascades text style to descendants: the label is a child that sets
        // its own size from the `Size` enum (`button_text_size`, which maps
        // to `text_xs`/`text_sm`/`text_base`) and so would overrule a size
        // from here -- but it sets no weight, and nothing else on that path
        // does either, so the platform's weight arrives. A size set here would
        // be shadowed on the label and still apply to anything else inside,
        // which is worse than not setting it; that remainder is
        // `content_style`, `pub(crate)` upstream (Tier U). Since 0.7.1 the
        // size it would shadow is `text_sm` at Medium (`sizing.rs:337-343`);
        // `next::geometry::button_label` gives a child label the platform's
        // size.
        .font_weight(css_weight(b.weight))
}

/// The theme's values a field's frame is made of: its stated height
/// ([`crate::next::geometry::input`], [`crate::next::geometry::select`],
/// [`crate::next::geometry::combobox`]; none for
/// [`crate::next::geometry::text_area`]), the padding sides it states, its
/// corner radius and its border width.
pub(crate) struct FieldFrame {
    pub(crate) min_height: Option<f32>,
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) radius: f32,
    pub(crate) border_width: f32,
}

/// `r` with the frame `f`, its height by the control-height rule at the
/// text-scaling factor `text_scale`.
fn field_frame(r: StyleRefinement, f: &FieldFrame, text_scale: f32) -> StyleRefinement {
    padding(height_rule(r, f.min_height, text_scale), f.padding)
        .rounded(px(f.radius))
        .border(px(f.border_width))
}

/// [`crate::next::geometry::input`] of the frame `f` and the font `font`.
pub(crate) fn input_from(
    f: &FieldFrame,
    font: &Font<'_>,
    line_height: f32,
    text_scale: f32,
) -> StyleRefinement {
    coloured_text(
        field_frame(StyleRefinement::default(), f, text_scale),
        font,
        line_height,
    )
}

/// [`crate::next::geometry::text_area`] of the frame `f`, whose padding is the stated one, and the
/// font `font`; `f`'s height is not read.
pub(crate) fn text_area_from(f: &FieldFrame, font: &Font<'_>, line_height: f32) -> StyleRefinement {
    let [top, right, bottom, left] = f.padding;
    let (across, down) = (
        f32::from(Size::Medium.input_px()),
        f32::from(Size::Medium.input_py()),
    );
    let rest = |stated: Option<f32>, editor: f32| stated.map(|v| (v - editor).max(0.0));
    let root = [
        rest(top, down),
        rest(right, across),
        rest(bottom, down),
        rest(left, across),
    ];
    coloured_text(
        padding(StyleRefinement::default(), root)
            .rounded(px(f.radius))
            .border(px(f.border_width)),
        font,
        line_height,
    )
}

/// The theme's values [`crate::next::geometry::menu_item`] is made of.
pub(crate) struct MenuRow {
    pub(crate) row_height: Option<f32>,
    pub(crate) min_row_height: Option<f32>,
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) icon_text_gap: f32,
}

/// [`crate::next::geometry::menu_item`] of the row `m` and the font `font`.
pub(crate) fn menu_item_from(
    m: &MenuRow,
    font: &Font<'_>,
    line_height: f32,
    text_scale: f32,
) -> StyleRefinement {
    let r = row_height_rule(m.row_height, m.min_row_height, text_scale);
    text(
        padding(r, m.padding).gap_x(px(m.icon_text_gap)),
        font,
        line_height,
    )
}

/// [`crate::next::geometry::list_item`] of the stated row height `row_height`, the padding's sides
/// `sides` (top, right, bottom, left), the row's font `font`, the line height
/// `line_height` and the text-scaling factor `text_scale`.
pub(crate) fn list_item_from(
    row_height: Option<f32>,
    sides: [Option<f32>; 4],
    font: &Font<'_>,
    line_height: f32,
    text_scale: f32,
) -> StyleRefinement {
    let r = height_rule(StyleRefinement::default(), row_height, text_scale);
    coloured_text(padding(r, sides), font, line_height)
}

/// The theme's values [`crate::next::geometry::tooltip`]'s bubble is made
/// of.
pub(crate) struct TooltipFrame {
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) radius: f32,
    pub(crate) background: Hsla,
    pub(crate) border_width: f32,
    pub(crate) border_color: Hsla,
}

/// [`crate::next::geometry::tooltip`]'s bubble of `t`, before its text and
/// shadow.
pub(crate) fn tooltip_frame(t: &TooltipFrame) -> StyleRefinement {
    padding(StyleRefinement::default(), t.padding)
        .rounded(px(t.radius))
        .bg(t.background)
        .border(px(t.border_width))
        .border_color(t.border_color)
}

/// `r` with [`crate::next::geometry::tooltip`]'s shadow in the colour `ink`,
/// where the theme gives
/// the tooltip a shadow, and with no shadow where `ink` is `None`.
pub(crate) fn with_tooltip_shadow(mut r: StyleRefinement, ink: Option<Hsla>) -> StyleRefinement {
    let shadow = match ink {
        Some(ink) => TOOLTIP_SHADOW
            .iter()
            .map(|&(y, blur, spread)| {
                BoxShadow::new(px(0.), px(y), ink)
                    .blur_radius(px(blur))
                    .spread_radius(px(spread))
            })
            .collect(),
        None => Vec::new(),
    };
    r.box_shadow = Some(shadow);
    r
}

/// The layers of gpui's `shadow_md`, which upstream gives a tooltip
/// (`src/tooltip.rs:124`), as (y offset, blur radius, spread radius) in
/// pixels (gpui-pre-macros 0.3.12 `src/styles.rs:445-448`).
const TOOLTIP_SHADOW: [(f32, f32, f32); 2] = [(4., 6., -1.), (2., 4., -2.)];

/// [`crate::next::geometry::tooltip_content`] of a tooltip `max_width` wide
/// with the given left and right paddings and an edge `border_width` wide,
/// under the rem `rem`, the installed theme's font size.
pub(crate) fn tooltip_content_from(
    max_width: f32,
    [left, right]: [Option<f32>; 2],
    border_width: f32,
    rem: f32,
) -> StyleRefinement {
    let upstream_side = TOOLTIP_UPSTREAM_PX_REM * rem;
    let left = left.unwrap_or(upstream_side);
    let right = right.unwrap_or(upstream_side);
    let inner = max_width - left - right - 2.0 * border_width;
    StyleRefinement::default().max_w(px(inner.max(0.0)))
}

/// Upstream's horizontal tooltip padding, `px_2` (`src/tooltip.rs:128`), in
/// rem: gpui's spacing suffix `2` is `rems(0.5)` (gpui-pre-macros
/// `src/styles.rs:949-950`).
const TOOLTIP_UPSTREAM_PX_REM: f32 = 0.5;

/// [`crate::next::geometry::popover`] of the padding sides, radius and border it is made of.
pub(crate) fn popover_from(
    sides: [Option<f32>; 4],
    radius: f32,
    border_width: f32,
    border_color: Hsla,
) -> StyleRefinement {
    padding(StyleRefinement::default(), sides)
        .rounded(px(radius))
        .border(px(border_width))
        .border_color(border_color)
}

/// [`crate::next::geometry::status_bar`] of the padding sides and the font it is made of.
pub(crate) fn status_bar_from(
    sides: [Option<f32>; 4],
    font: &Font<'_>,
    line_height: f32,
) -> StyleRefinement {
    coloured_text(
        padding(StyleRefinement::default(), sides),
        font,
        line_height,
    )
}

/// The theme's values [`crate::next::geometry::dialog`] is made of; a size
/// the theme leaves unstated is `None`, and the dialog keeps upstream's.
pub(crate) struct DialogFrame {
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) min_width: Option<f32>,
    pub(crate) min_height: Option<f32>,
    pub(crate) max_height: Option<f32>,
    pub(crate) radius: f32,
    pub(crate) background: Hsla,
    pub(crate) border_color: Hsla,
    /// The edge's width where the theme states it (0 where it draws no
    /// line); `None` keeps upstream's.
    pub(crate) border_width: Option<f32>,
}

/// [`crate::next::geometry::dialog`] of the frame `d`.
pub(crate) fn dialog_from(d: &DialogFrame) -> StyleRefinement {
    let mut r = padding(StyleRefinement::default(), d.padding)
        .rounded(px(d.radius))
        .bg(d.background)
        .border_color(d.border_color);
    if let Some(w) = d.border_width {
        r = r.border(px(w));
    }
    if let Some(w) = d.min_width {
        r = r.min_w(px(w));
    }
    if let Some(h) = d.min_height {
        r = r.min_h(px(h));
    }
    if let Some(h) = d.max_height {
        r = r.max_h(px(h));
    }
    r
}

/// [`crate::next::geometry::input_group_button`] of the button radius
/// `radius`.
pub(crate) fn input_group_button_from(radius: f32) -> StyleRefinement {
    StyleRefinement::default().rounded(px(radius))
}

/// [`crate::next::geometry::dialog_footer`] of the gap between the buttons
/// `gap`.
pub(crate) fn dialog_footer_from(gap: f32) -> StyleRefinement {
    StyleRefinement::default().gap(px(gap))
}

/// [`crate::next::geometry::list`] of an edge `border_width` wide in `border_color`, corners of
/// `radius` and the fill `background`.
pub(crate) fn list_from(
    border_width: f32,
    border_color: Hsla,
    radius: f32,
    background: Hsla,
) -> StyleRefinement {
    StyleRefinement::default()
        .border(px(border_width))
        .border_color(border_color)
        .rounded(px(radius))
        .bg(background)
        .overflow_hidden()
}

/// [`crate::next::geometry::progress`] of the track's height, corner radius and minimum width.
pub(crate) fn progress_from(height: f32, radius: f32, min_width: f32) -> StyleRefinement {
    StyleRefinement::default()
        .h(px(height))
        .rounded(px(radius))
        .min_w(px(min_width))
}

/// The theme's values [`crate::next::geometry::group_box_content`] is made
/// of.
pub(crate) struct CardFrame {
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) radius: Option<f32>,
    pub(crate) border_width: Option<f32>,
    pub(crate) border_color: Option<Hsla>,
    pub(crate) background: Hsla,
}

/// [`crate::next::geometry::group_box_content`] of the card `c`; unstated,
/// its border and radius are gpui-component's.
pub(crate) fn group_box_content_from(c: &CardFrame) -> StyleRefinement {
    let r = padding(StyleRefinement::default(), c.padding);
    let r = c.radius.into_iter().fold(r, |r, v| r.rounded(px(v)));
    match (c.border_width, c.border_color) {
        (Some(width), Some(color)) => r.border(px(width)).border_color(color).bg(c.background),
        _ => r.bg(c.background),
    }
}

/// [`crate::next::geometry::accordion_title`] of the header's height and
/// text colour.
pub(crate) fn accordion_title_from(height: f32, text: Hsla) -> StyleRefinement {
    StyleRefinement::default().h(px(height)).text_color(text)
}

/// [`crate::next::geometry::accordion`] of the expander's border colour, and
/// of its edge's width where the theme draws no line, 0 (`None` keeps
/// upstream's).
pub(crate) fn accordion_from(border: Hsla, width: Option<f32>) -> StyleRefinement {
    let style = StyleRefinement::default().border_color(border);
    match width {
        Some(width) => style.border(px(width)),
        None => style,
    }
}

/// [`crate::next::geometry::accordion_hover`] of the hovered header's fill,
/// `None` where the theme states none.
pub(crate) fn accordion_hover_from(fill: Option<Hsla>) -> StyleRefinement {
    match fill {
        Some(fill) => StyleRefinement::default().bg(fill),
        None => StyleRefinement::default(),
    }
}

/// The metrics `Checkbox` and `Radio` share
/// ([`crate::next::geometry::checkbox`], [`crate::next::geometry::radio`]):
/// the gap `gap` between the indicator and the label.
pub(crate) fn label_gap(gap: f32) -> StyleRefinement {
    StyleRefinement::default().gap(px(gap))
}

/// The theme's values a combo box trigger's frame is made of, the metrics
/// [`crate::next::geometry::select`] and [`crate::next::geometry::combobox`]
/// share: the field's frame, whether the theme states an arrow column, and
/// the minimum width.
pub(crate) struct ComboFrame {
    pub(crate) field: FieldFrame,
    pub(crate) arrow_area: bool,
    pub(crate) min_width: f32,
}

/// The refinement of the trigger's frame `c`.
fn combo_frame(c: &ComboFrame, text_scale: f32) -> StyleRefinement {
    let [top, right, bottom, left] = c.field.padding;
    let right = if c.arrow_area { None } else { right };
    let f = FieldFrame {
        padding: [top, right, bottom, left],
        ..c.field
    };
    field_frame(StyleRefinement::default(), &f, text_scale).min_w(px(c.min_width))
}

/// [`crate::next::geometry::select`] of the frame `c` and the font `font`.
pub(crate) fn select_from(
    c: &ComboFrame,
    font: &Font<'_>,
    line_height: f32,
    text_scale: f32,
) -> StyleRefinement {
    coloured_text(combo_frame(c, text_scale), font, line_height)
}

/// [`crate::next::geometry::combobox`] of the frame `c` and the font `font`.
pub(crate) fn combobox_from(
    c: &ComboFrame,
    font: &Font<'_>,
    line_height: f32,
    text_scale: f32,
) -> StyleRefinement {
    text(combo_frame(c, text_scale), font, line_height)
}

/// [`crate::next::geometry::title_bar_inactive`] of the inactive bar's fill
/// `bar` and text colour `text`, over the window's fill `background`.
pub(crate) fn title_bar_inactive_from(bar: Hsla, background: Hsla, text: Hsla) -> StyleRefinement {
    StyleRefinement::default()
        .bg(title_bar_gradient(bar, background))
        .text_color(text)
}

/// The weight of the bar's own colour in the colour its gradient starts
/// from, the window background's being the rest: upstream's
/// `default_title_bar_background` (`src/title_bar.rs:25-30`), which is
/// private.
const TITLE_BAR_GRADIENT_OWN: f32 = 0.55;

/// Upstream's title-bar fill (`src/title_bar.rs:22-37`) from `bar` and
/// `background`: a top-to-bottom gradient from `bar` mixed with
/// `background` in gamma-encoded RGB, [`TITLE_BAR_GRADIENT_OWN`] to the
/// rest, down to `bar` itself.
fn title_bar_gradient(bar: gpui::Hsla, background: gpui::Hsla) -> gpui::Background {
    let (b, w) = (bar.to_rgb(), background.to_rgb());
    let own = TITLE_BAR_GRADIENT_OWN;
    let rest = 1. - own;
    let start = gpui::Hsla::from(gpui::Rgba {
        r: b.r * own + w.r * rest,
        g: b.g * own + w.g * rest,
        b: b.b * own + w.b * rest,
        a: b.a * own + w.a * rest,
    });
    gpui::linear_gradient(
        180.,
        gpui::linear_color_stop(start, 0.),
        gpui::linear_color_stop(bar, 1.),
    )
}

/// The theme's values [`crate::next::geometry::toolbar`] is made of.
pub(crate) struct ToolbarFrame {
    pub(crate) bar_height: Option<f32>,
    pub(crate) item_gap: Option<f32>,
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) background: Hsla,
    pub(crate) border_width: f32,
    pub(crate) border_color: Hsla,
}

/// [`crate::next::geometry::toolbar`] of the bar `t` and the font `font`.
pub(crate) fn toolbar_from(t: &ToolbarFrame, font: &Font<'_>, line_height: f32) -> StyleRefinement {
    let r = coloured_text(StyleRefinement::default(), font, line_height).h_auto();
    let r = match t.bar_height {
        Some(h) => r.min_h(px(h)),
        None => r.min_h_auto(),
    };
    let r = match t.item_gap {
        Some(g) => r.gap(px(g)),
        None => r,
    };
    padding(r, t.padding)
        .bg(t.background)
        .border_b(px(t.border_width))
        .border_color(t.border_color)
}

// --- Size helpers (spec §9.3) -------------------------------------------------

/// [`crate::next::geometry::spinner_size`] of the spinner's diameter.
pub(crate) fn spinner_size_from(diameter: f32) -> Size {
    Size::Size(px(diameter))
}

/// [`crate::next::geometry::data_table_size`] of the stated row height
/// `row_height`, the scaled size `font_size` of the row's label, the line
/// height `line_height` and the text-scaling factor `text_scale`.
pub(crate) fn data_table_size_from(
    row_height: Option<f32>,
    font_size: f32,
    line_height: f32,
    text_scale: f32,
) -> Size {
    let stated = row_height.map_or_else(|| Size::Medium.table_row_height(), px);
    Size::Size(row_height_fit(stated, font_size, line_height, text_scale))
}

/// [`crate::next::geometry::list_header_height`] of the stated header height
/// `header_height`, with [`data_table_size_from`]'s other inputs.
pub(crate) fn list_header_height_from(
    header_height: Option<f32>,
    font_size: f32,
    line_height: f32,
    text_scale: f32,
) -> Option<Pixels> {
    header_height.map(|h| row_height_fit(px(h), font_size, line_height, text_scale))
}

/// The bottom border upstream draws under a `DataTable` row and under its
/// header row, inside the row's height: `border_b_1()` (`src/table/state.rs:2375`,
/// the header's `:2187-2188`), 1 px (gpui-pre-macros 0.3.12 `src/styles.rs:1336-1340`).
const TABLE_ROW_BORDER: f32 = 1.0;

/// A `DataTable` row's height by the control-height rule
/// ([`crate::next::geometry`]'s module doc): at a text-scaling factor of 1
/// or less `stated`, verbatim; above 1 at least the line box of the scaled
/// font size `font_size` at the line height `line_height`
/// (`typography.line_height_multiplier`), rounded up, upstream's own top and
/// bottom cell padding for `Size::Size` and the row's bottom border
/// ([`TABLE_ROW_BORDER`]). A `Size` is a number, so the growth the
/// single-line controls get from an automatic height is computed here.
fn row_height_fit(stated: Pixels, font_size: f32, line_height: f32, text_scale: f32) -> Pixels {
    if text_scale <= 1.0 {
        return stated;
    }
    let padding = Size::Size(stated).table_cell_padding();
    let line = (font_size * line_height).ceil();
    let fit = line + f32::from(padding.top) + f32::from(padding.bottom) + TABLE_ROW_BORDER;
    px(f32::from(stated).max(fit))
}

/// The `Size` of an icon `size` pixels square.
pub(crate) fn icon_size(size: f32) -> Size {
    Size::Size(px(size))
}

// --- Scroll containers --------------------------------------------------------

/// [`crate::next::geometry::scrollbar_gutter`] of scrollbars that are overlays where `overlay`, in
/// a track `track_width` wide.
pub(crate) fn scrollbar_gutter_from(overlay: bool, track_width: Pixels) -> StyleRefinement {
    if overlay {
        return StyleRefinement::default();
    }
    StyleRefinement::default().pr(track_width)
}

// --- Builder helpers (spec §9.3) ----------------------------------------------

/// [`crate::next::geometry::input_height`] of the stated height `min_height`.
pub(crate) fn input_height_from(
    min_height: Option<f32>,
    line_height: f32,
    text_scale: f32,
) -> StyleRefinement {
    height_rule(
        line_height_of(StyleRefinement::default(), line_height),
        min_height,
        text_scale,
    )
}

/// The theme's values a field's fill is made of
/// ([`crate::next::geometry::input_fill`],
/// [`crate::next::geometry::combo_box_fill`]): the fill at rest, the
/// disabled fill where the theme states one, the disabled text colour and
/// opacity.
pub(crate) struct FieldFill {
    pub(crate) rest: Hsla,
    pub(crate) disabled_fill: Option<Hsla>,
    pub(crate) disabled_text: Hsla,
    pub(crate) disabled_opacity: f32,
}

/// [`crate::next::geometry::input_fill`] and
/// [`crate::next::geometry::combo_box_fill`] of the fill `f`.
pub(crate) fn field_fill(f: &FieldFill, disabled: bool) -> StyleRefinement {
    if disabled {
        StyleRefinement::default()
            .bg(f.disabled_fill.unwrap_or(f.rest))
            .text_color(f.disabled_text)
            .opacity(unit(f.disabled_opacity))
    } else {
        StyleRefinement::default().bg(f.rest)
    }
}

/// An opacity for gpui: clamped to 0–1, and 1 (no fade) where it is not a
/// finite number.
fn unit(opacity: f32) -> f32 {
    if opacity.is_finite() {
        opacity.clamp(0., 1.)
    } else {
        1.
    }
}

/// [`crate::next::geometry::button_disabled`] of the disabled fill `fill` (`None` where the theme
/// states none), the resting fill `rest`, the label colour `text` and the
/// opacity `opacity`.
pub(crate) fn button_disabled_from(
    fill: Option<Hsla>,
    rest: Hsla,
    text: Hsla,
    opacity: f32,
) -> StyleRefinement {
    StyleRefinement::default()
        .bg(fill.unwrap_or(rest))
        .text_color(text)
        .opacity(unit(opacity))
}

/// [`crate::next::geometry::button_checked`] of the checked label colour and fill, each `None`
/// where the theme states none, and the pressed ones, which stand in for
/// them there; where neither label is given the refinement sets no text
/// colour, and upstream's selected label stands. The 0.8.0 builder gives no
/// pressed pair (spec §10, rule 0a).
pub(crate) fn button_checked_from(
    checked_text: Option<Hsla>,
    pressed_text: Option<Hsla>,
    checked_fill: Option<Hsla>,
    pressed_fill: Option<Hsla>,
) -> StyleRefinement {
    let r = match checked_text.or(pressed_text) {
        Some(color) => StyleRefinement::default().text_color(color),
        None => StyleRefinement::default(),
    };
    match checked_fill.or(pressed_fill) {
        Some(fill) => r.bg(fill),
        None => r,
    }
}

/// [`crate::next::geometry::toolbar_button_rest`] where the theme states the hover outline
/// (`outlined`), of the button's border width `w` and padding sides.
pub(crate) fn toolbar_button_rest_from(
    outlined: bool,
    w: f32,
    [top, right, bottom, left]: [Option<f32>; 4],
) -> StyleRefinement {
    if !outlined {
        return StyleRefinement::default();
    }
    let less = |side: Option<f32>| side.map(|v| (v - w).max(0.0));
    let inside = [less(top), less(right), less(bottom), less(left)];
    padding(StyleRefinement::default(), inside)
        .bg(Hsla::transparent_black())
        .border(px(w))
        .border_color(Hsla::transparent_black())
}

/// The theme's values [`crate::next::geometry::toolbar_button_checked`] is
/// made of, each named after its 0.7.2 field and `None` where the theme
/// states none: the toolbar's (`toolbar.button_*`) and the push button's
/// (`button.checked_text_color`, `button.active_text_color`,
/// `button.active_background`). The 0.8.0 builder takes no fill or label of
/// another state (spec §10, rule 0a): it gives no `button_active_background`
/// and no `active_text_color`, and as `active_background` gpui-component's own
/// selected ghost's fill.
pub(crate) struct ToolbarChecked {
    pub(crate) button_checked_background: Option<Hsla>,
    pub(crate) button_active_background: Option<Hsla>,
    pub(crate) button_checked_border_color: Option<Hsla>,
    pub(crate) checked_text_color: Option<Hsla>,
    pub(crate) active_text_color: Option<Hsla>,
    pub(crate) active_background: Option<Hsla>,
}

/// [`crate::next::geometry::toolbar_button_checked`] of the values `t`: with
/// a checked fill, the text
/// colour `checked_text_color`, else `active_text_color`, else none set, so
/// the variant's own foreground letters it.
pub(crate) fn toolbar_button_checked_from(t: &ToolbarChecked) -> StyleRefinement {
    let text = t
        .button_checked_background
        .and(t.checked_text_color.or(t.active_text_color));
    let r = match text {
        Some(color) => StyleRefinement::default().text_color(color),
        None => StyleRefinement::default(),
    };
    match t
        .button_checked_background
        .or(t.button_active_background)
        .or(t.active_background)
    {
        Some(fill) => checked_pen(r.bg(fill), t),
        None => checked_pen(r, t),
    }
}

/// [`crate::next::geometry::default_button_rest`] of the default button's fill and frame, each
/// `None` where the theme states none, and the ordinary button's frame
/// `border`, which stands in for the default one there.
pub(crate) fn default_button_rest_from(
    fill: Option<Hsla>,
    frame: Option<Hsla>,
    border: Hsla,
) -> Option<StyleRefinement> {
    let fill = fill?;
    Some(
        StyleRefinement::default()
            .bg(fill)
            .border_color(frame.unwrap_or(border)),
    )
}

/// A row's height for [`crate::next::geometry::menu_item`]: `stated`, a fixed
/// height, by the control-height rule ([`height_rule`]); where it is `None`,
/// at least `least`, a least height the content grows past (`min_h` is the
/// border box); nothing where both are `None`. A stated fixed height wins
/// over the least one (docs/platform-facts.md §2.6).
fn row_height_rule(stated: Option<f32>, least: Option<f32>, text_scale: f32) -> StyleRefinement {
    match (stated, least) {
        (None, Some(least)) => StyleRefinement::default().min_h(px(least)),
        _ => height_rule(StyleRefinement::default(), stated, text_scale),
    }
}

/// `r` with a checked toolbar Button's pen
/// ([`crate::next::geometry::toolbar_button_checked`]): its border colour
/// `button_checked_border_color` where the theme states it, drawn at the
/// width [`crate::next::geometry::toolbar_button_rest`] gives the border; `r`
/// as it is where the theme states none.
fn checked_pen(r: StyleRefinement, t: &ToolbarChecked) -> StyleRefinement {
    match t.button_checked_border_color {
        Some(pen) => r.border_color(pen),
        None => r,
    }
}

/// [`crate::next::geometry::list_item_selected`] of the selected row's text
/// colour `text`.
pub(crate) fn list_item_selected_from(text: Hsla) -> StyleRefinement {
    StyleRefinement::default().text_color(text)
}

/// [`crate::next::geometry::link`] of the font `font`, the fill `background`, and whether the link
/// is underlined at rest.
pub(crate) fn link_from(
    font: &Font<'_>,
    line_height: f32,
    background: Hsla,
    underlined: bool,
) -> StyleRefinement {
    let r = text(StyleRefinement::default(), font, line_height).bg(background);
    if underlined { r } else { r.text_decoration_0() }
}

/// One of the four layout metrics ([`crate::next::geometry::widget_gap`] and
/// the three beside it), `None` where the theme states none.
pub(crate) fn layout_metric(v: Option<f32>) -> Option<Pixels> {
    v.map(px)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::next::{self, Mapped};
    use gpui::{AbsoluteLength, DefiniteLength, Length};
    use native_theme::next::{
        ButtonRule, Preset, ResolvedTheme as NextResolved, TextPatch, TextStyle,
        Theme as NextTheme, ThemeContext, ThemePatch, WidgetState, WindowState,
    };

    fn len(v: f32) -> Option<Length> {
        Some(px(v).into())
    }
    fn def(v: f32) -> Option<DefiniteLength> {
        Some(px(v).into())
    }
    fn abs(v: f32) -> Option<AbsoluteLength> {
        Some(px(v).into())
    }
    /// A stated side as the refinement carries it; an unstated one is unset.
    fn side(v: Option<f32>) -> Option<DefiniteLength> {
        v.map(|v| px(v).into())
    }
    /// The text scales the builders are compared at: 1, one above and one
    /// below it, for the control-height rule's two arms.
    const FACTORS: &[f32] = &[1.0, 1.5, 0.8];

    /// Every bundled preset in both schemes at every factor of [`FACTORS`],
    /// resolved by the 0.8.0 model at that text scale, with its label and
    /// the scale.
    fn next_cases() -> Vec<(String, NextResolved, f32)> {
        let mut cases = Vec::new();
        for &preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                for &s in FACTORS {
                    let r = NextTheme::preset(preset).resolve(&ctx.clone().with_text_scale(s));
                    let at = format!("{preset:?}/{:?} at {s}", ctx.scheme);
                    assert_eq!(r.context.text_scale, s, "{at}: the resolved text scale");
                    cases.push((at, r, s));
                }
            }
        }
        cases
    }

    /// Every bundled preset in both schemes at a text scale of 1, with its
    /// label.
    fn next_unscaled() -> Vec<(String, NextResolved)> {
        let mut cases = Vec::new();
        for &preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let at = format!("{preset:?}/{:?}", ctx.scheme);
                cases.push((at, NextTheme::preset(preset).resolve(&ctx)));
            }
        }
        cases
    }

    /// Asserts the refinement carries exactly the stated sides of `p`, top,
    /// right, bottom, left, each `Some` where stated, and returns how many
    /// sides were stated: comparing `None` with `None` checks nothing, so a
    /// caller has to see that some side was compared as `Some`.
    #[must_use]
    fn assert_sides(out: &StyleRefinement, p: [Option<f32>; 4], what: &str) -> usize {
        let [top, right, bottom, left] = p;
        assert_eq!(out.padding.top, side(top), "{what}: top");
        assert_eq!(out.padding.right, side(right), "{what}: right");
        assert_eq!(out.padding.bottom, side(bottom), "{what}: bottom");
        assert_eq!(out.padding.left, side(left), "{what}: left");
        p.iter().filter(|v| v.is_some()).count()
    }

    /// The control-height rule: the platform's line height,
    /// `typography.line_height_multiplier`; the stated height at s <= 1,
    /// above 1 a stated minimum and an automatic height.
    fn assert_next_height_rule(
        out: &StyleRefinement,
        r: &NextResolved,
        stated: Option<f32>,
        s: f32,
        what: &str,
    ) {
        assert_eq!(
            out.text.line_height,
            Some(relative(r.typography.line_height_multiplier)),
            "{what}: the platform's line height"
        );
        let Some(stated) = stated else {
            assert_eq!(out.size.height, None, "{what}: no stated height");
            assert_eq!(out.min_size.height, None, "{what}: no stated minimum");
            return;
        };
        if s <= 1.0 {
            assert_eq!(out.size.height, len(stated), "{what}: height");
            assert_eq!(out.min_size.height, None, "{what}: no minimum");
        } else {
            assert_eq!(
                out.min_size.height,
                len(stated),
                "{what}: min height above 1"
            );
            assert_eq!(
                out.size.height,
                Some(Length::Auto),
                "{what}: automatic height above 1"
            );
        }
    }

    /// The stated values a test's assertions compared, per builder and kind,
    /// over its cases: padding sides through [`assert_sides`], optional
    /// heights through [`assert_next_height_rule`].
    #[derive(Default)]
    struct NextStated(std::collections::BTreeMap<(String, &'static str), usize>);
    impl NextStated {
        fn padding(&mut self, out: &StyleRefinement, p: [Option<f32>; 4], what: &str) {
            *self.0.entry((what.to_owned(), "padding side")).or_default() +=
                assert_sides(out, p, what);
        }
        fn height(
            &mut self,
            out: &StyleRefinement,
            r: &NextResolved,
            stated: Option<f32>,
            s: f32,
            what: &str,
        ) {
            assert_next_height_rule(out, r, stated, s, what);
            *self.0.entry((what.to_owned(), "height")).or_default() +=
                usize::from(stated.is_some());
        }
        /// Fails for a builder whose cases stated none of a kind: its
        /// assertions of that kind compared `None` with `None` and tested
        /// nothing.
        fn assert_each_compared(&self) {
            for ((what, kind), n) in &self.0 {
                assert!(
                    *n > 0,
                    "{what}: no case states a {kind}, so the builder's {kind} \
                     was compared with nothing; add a case that states one"
                );
            }
        }
    }

    /// A family, text size, weight, style and the platform's line height,
    /// which every builder that sets a text size carries, of a 0.8.0 text
    /// style, whose size the theme's text scale has already scaled.
    fn assert_next_text(out: &StyleRefinement, r: &NextResolved, text: &TextStyle, what: &str) {
        assert_eq!(
            out.text.font_family,
            Some(crate::font_family(&text.family)),
            "{what}: family"
        );
        assert_eq!(out.text.font_size, abs(text.size_px), "{what}: size");
        assert_eq!(
            out.text.line_height,
            Some(relative(r.typography.line_height_multiplier)),
            "{what}: line height"
        );
        assert_eq!(
            out.text.font_weight,
            Some(FontWeight(f32::from(text.weight))),
            "{what}: weight"
        );
        assert_eq!(
            out.text.font_style,
            crate::next::font_style(text.style),
            "{what}: style"
        );
    }

    #[test]
    fn button_refinement_matches_theme_values() -> Mapped<()> {
        let mut stated = NextStated::default();
        for (at, r, s) in next_cases() {
            let body = r.button.body(WidgetState::NONE);
            let label = r.button.label(WidgetState::NONE);
            let out = next::geometry::button(&r)?;
            let [top, _, bottom, _] = next::padding_of(&body);
            let grows = body.min_size[1].is_none() && (top.is_some() || bottom.is_some());
            *stated
                .0
                .entry(("button".to_owned(), "vertical padding with no height"))
                .or_default() += usize::from(grows);
            if grows {
                // No stated height but a stated top or bottom padding: an
                // automatic height, so the padding is drawn (`button_from`).
                assert_eq!(
                    out.text.line_height,
                    Some(relative(r.typography.line_height_multiplier)),
                    "{at}: the platform's line height"
                );
                assert_eq!(
                    out.size.height,
                    Some(Length::Auto),
                    "{at}: automatic height"
                );
                assert_eq!(out.min_size.height, None, "{at}: no stated minimum");
            } else {
                stated.height(&out, &r, body.min_size[1], s, "button");
            }
            assert_eq!(
                out.min_size.width,
                len(next::stated(
                    body.min_size[0],
                    "button.body(NONE).min_size[0]"
                )?),
                "{at}"
            );
            stated.padding(&out, next::padding_of(&body), "button");
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(&body, "button.body(NONE).corners")?.max(0.0)),
                "{at}"
            );
            assert_eq!(
                out.border_widths.top,
                abs(next::stroke_width(&body, "button.body(NONE).stroke.width")?),
                "{at}"
            );
            assert_eq!(
                out.border_color,
                Some(next::stroke_color(&body, "button.body(NONE).stroke.color")?),
                "{at}"
            );
            assert_eq!(
                out.text.font_size, None,
                "{at}: button label size is inner (Tier U), not set here"
            );
            // The weight is not inner: nothing on the label's path sets one,
            // so this one cascades. The showcase's ten Button panels called it
            // "hardcoded" for as long as the connector declined to carry it.
            assert_eq!(
                out.text.font_weight,
                Some(FontWeight(f32::from(label.weight))),
                "{at}: the platform states a button font weight and nothing upstream \
                 overrides it, so the builder carries it"
            );
        }
        stated.assert_each_compared();
        Ok(())
    }

    #[test]
    fn button_label_carries_the_button_font() -> Mapped<()> {
        for (at, r, _) in next_cases() {
            let out = next::geometry::button_label(&r)?;
            assert_next_text(&out, &r, &r.button.label(WidgetState::NONE), &at);
            assert_eq!(
                out.text.color, None,
                "{at}: the label takes the button's state colours"
            );
        }
        Ok(())
    }

    #[test]
    fn button_label_follows_the_button_font_not_the_body_font() -> Mapped<()> {
        let mut r = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let size = r.typography.body.size_px + 3.0;
        r.apply_patch(
            &ThemePatch::new().button(ButtonRule::new().label(TextPatch::new().size_px(size))),
        );
        assert_eq!(
            r.button.label(WidgetState::NONE).size_px,
            size,
            "the patch did not take"
        );
        let out = next::geometry::button_label(&r)?;
        assert_eq!(out.text.font_size, abs(size));
        Ok(())
    }

    #[test]
    fn toggle_is_the_button_labels_text() -> Mapped<()> {
        for (at, r, _) in next_cases() {
            let out = next::geometry::toggle(&r)?;
            assert_eq!(out, next::geometry::button_label(&r)?, "{at}");
            assert_eq!(out.size.height, None, "{at}");
            assert_eq!(out.padding, Default::default(), "{at}");
            assert_eq!(out.corner_radii, Default::default(), "{at}");
            assert_eq!(out.border_widths, Default::default(), "{at}");
        }
        Ok(())
    }

    /// The row the theme states, or upstream's Medium one, grown by
    /// [`row_height_fit`], whose formula `tests/seams.rs` checks against the
    /// drawn row (`a_data_table_row_holds_its_text_at_every_scale`).
    #[test]
    fn data_table_size_falls_back_to_upstream_medium() -> Mapped<()> {
        let mut stated = 0;
        let mut unstated = 0;
        let mut grown = 0;
        for (at, r, s) in next_cases() {
            let l = &r.list;
            let base = match l.row(WidgetState::NONE).min_size[1] {
                Some(h) => {
                    stated += 1;
                    px(h)
                }
                None => {
                    unstated += 1;
                    Size::Medium.table_row_height()
                }
            };
            let expected = row_height_fit(
                base,
                l.item_label(WidgetState::NONE).size_px,
                r.typography.line_height_multiplier,
                s,
            );
            if expected != base {
                grown += 1;
            }
            assert!(
                matches!(next::geometry::data_table_size(&r)?, Size::Size(h) if h == expected),
                "{at}"
            );
        }
        assert!(
            stated > 0 && unstated > 0 && grown > 0,
            "both branches, and a row grown with its text, must be exercised"
        );
        Ok(())
    }

    /// The stated header height, `list.header(NONE).min_size[1]`, at a text
    /// scale of 1, grown with the font the header draws in above it, and
    /// nothing where the theme states none, so the DataTable keeps its
    /// header at the row height: adwaita states 30, kde-breeze none.
    #[test]
    fn list_header_height_is_the_stated_height_or_none() -> Mapped<()> {
        let adwaita = NextTheme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        let header = |r: &NextResolved| r.list.header(WidgetState::NONE).min_size[1];
        assert_eq!(header(&adwaita), Some(30.0), "precondition");
        assert_eq!(
            next::geometry::list_header_height(&adwaita)?,
            Some(px(30.0))
        );
        let breeze = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        assert_eq!(header(&breeze), None, "precondition");
        assert_eq!(next::geometry::list_header_height(&breeze)?, None);
        let (mut grown, mut stated, mut unstated) = (false, 0usize, 0usize);
        for (at, r, s) in next_cases() {
            let height = header(&r);
            let expected = height.map(|h| {
                row_height_fit(
                    px(h),
                    r.list.item_label(WidgetState::NONE).size_px,
                    r.typography.line_height_multiplier,
                    s,
                )
            });
            grown |= expected != height.map(px);
            stated += usize::from(height.is_some());
            unstated += usize::from(height.is_none());
            assert_eq!(next::geometry::list_header_height(&r)?, expected, "{at}");
        }
        assert!(grown, "no case grows a header with its text");
        assert!(stated > 0 && unstated > 0, "both arms must be exercised");
        Ok(())
    }

    /// The header text is drawn in the table container's font, which
    /// [`table`] gives `list.item_label(NONE)`; `list.header_label(NONE)`
    /// reaches only the header's colour. A header font smaller than the item
    /// font must not leave the stated header too short for it.
    #[test]
    fn a_header_grows_with_the_font_it_draws_in() -> Mapped<()> {
        use native_theme::next::ListRule;
        let factor = 2.0;
        let mut r = NextTheme::preset(Preset::Adwaita)
            .resolve(&ThemeContext::light().with_text_scale(factor));
        let stated = next::stated(
            r.list.header(WidgetState::NONE).min_size[1],
            "list.header(NONE).min_size[1]",
        )?;
        r.apply_patch(
            &ThemePatch::new().list(
                ListRule::new()
                    .item_label(TextPatch::new().size_px(stated))
                    .header_label(TextPatch::new().size_px(1.0)),
            ),
        );
        let expected = row_height_fit(
            px(stated),
            r.list.item_label(WidgetState::NONE).size_px,
            r.typography.line_height_multiplier,
            factor,
        );
        assert_ne!(
            expected,
            px(stated),
            "precondition: the item font needs growth"
        );
        assert_eq!(next::geometry::list_header_height(&r)?, Some(expected));
        Ok(())
    }

    #[test]
    fn dialog_entrance_maps_each_style_to_a_fade() -> Mapped<()> {
        use gpui_component::dialog::DialogEntrance;
        use native_theme::next::DialogEntranceStyle;
        let mut r = NextTheme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        for (style, expected) in [
            (
                Some(DialogEntranceStyle::ScaleFade),
                Some(DialogEntrance::Fade),
            ),
            (
                Some(DialogEntranceStyle::FadeRise),
                Some(DialogEntrance::Fade),
            ),
            (Some(DialogEntranceStyle::Fade), Some(DialogEntrance::Fade)),
            (Some(DialogEntranceStyle::None), Some(DialogEntrance::None)),
            (None, None),
        ] {
            r.dialog.entrance = style;
            assert_eq!(next::geometry::dialog_entrance(&r)?, expected, "{style:?}");
        }
        Ok(())
    }

    #[test]
    fn input_refinement_matches_theme_values() -> Mapped<()> {
        let mut stated = NextStated::default();
        for (at, r, s) in next_cases() {
            let field = r.input.field(WidgetState::NONE);
            let out = next::geometry::input(&r)?;
            stated.height(&out, &r, field.min_size[1], s, "input");
            stated.padding(&out, next::padding_of(&field), "input");
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(&field, "input.field(NONE).corners")?.max(0.0)),
                "{at}"
            );
            assert_eq!(
                out.border_widths.top,
                abs(next::stroke_width(
                    &field,
                    "input.field(NONE).stroke.width"
                )?),
                "{at}"
            );
            assert_next_text(&out, &r, &r.input.text(WidgetState::NONE), &at);
        }
        stated.assert_each_compared();
        Ok(())
    }

    /// `input` and `text_area` letter the field in
    /// `input.text(NONE).color`: the Input root sets no text colour
    /// (`input/input.rs:715-808`) and gpui-base paints the field's text in
    /// the window's (gpui-base `input/base/element.rs:3182-3185`), which is
    /// `foreground`, fed from `colors.window.foreground`. Some preset states
    /// another.
    #[test]
    fn a_field_draws_its_text_in_the_platforms_input_colour() -> Mapped<()> {
        let mut differs = Vec::new();
        for (at, r) in next_unscaled() {
            let ink = Some(next::text_color(
                &r.input.text(WidgetState::NONE),
                "input.text(NONE).color",
            )?);
            assert_eq!(
                next::geometry::input(&r)?.text.color,
                ink,
                "{at}: input text"
            );
            assert_eq!(
                next::geometry::text_area(&r)?.text.color,
                ink,
                "{at}: text area text"
            );
            if ink != r.colors.window.foreground.map(next::hsla) {
                differs.push(at);
            }
        }
        assert!(
            !differs.is_empty(),
            "no preset states an input text colour other than the window's \
             any more, so this test proves nothing"
        );
        Ok(())
    }

    /// `input_fill` is `input.field(NONE).fill`, or for a disabled field
    /// `input.field(DISABLED).fill` where a rule states it (the enabled fill
    /// where none does) and `input.text(DISABLED).color`, faded by
    /// `input.disabled_opacity`; it carries nothing else.
    #[test]
    fn input_fill_is_the_platforms_in_either_state() -> Mapped<()> {
        let mut stated_disabled = 0usize;
        for (at, r) in next_unscaled() {
            let i = &r.input;
            let rest = next::fill(&i.field(WidgetState::NONE), "input.field(NONE).fill")?;
            let enabled = next::geometry::input_fill(&r, false)?;
            assert_eq!(enabled.background, Some(rest.into()), "{at}: enabled fill");
            assert_eq!(enabled.opacity, None, "{at}: enabled, no fade");
            assert_eq!(enabled.text.color, None, "{at}: enabled, input's text");
            let disabled = next::geometry::input_fill(&r, true)?;
            let disabled_fill = next::state_fill_of(
                &i.field(WidgetState::DISABLED),
                "input.field(DISABLED).fill",
            )?;
            assert_eq!(
                disabled.background,
                Some(disabled_fill.unwrap_or(rest).into()),
                "{at}: disabled fill"
            );
            assert_eq!(
                disabled.opacity,
                Some(next::stated(i.disabled_opacity, "input.disabled_opacity")?),
                "{at}: disabled fade"
            );
            assert_eq!(
                disabled.text.color,
                Some(next::text_color(
                    &i.text(WidgetState::DISABLED),
                    "input.text(DISABLED).color"
                )?),
                "{at}: disabled text"
            );
            stated_disabled += usize::from(disabled_fill.is_some());
            let bare = StyleRefinement {
                background: None,
                opacity: None,
                text: Default::default(),
                ..disabled
            };
            assert_eq!(
                bare,
                StyleRefinement::default(),
                "{at}: only the fill, the text colour and the fade"
            );
        }
        assert!(stated_disabled > 0, "no preset states a disabled fill");
        Ok(())
    }

    /// `accordion_hover` is `expander.header(HOVER).fill` where a rule states
    /// it, and nothing where none does: an unset soft hover is the row at
    /// rest.
    #[test]
    fn accordion_hover_is_the_stated_hover_or_nothing() -> Mapped<()> {
        let (mut stated, mut unstated) = (0usize, 0usize);
        for (at, r) in next_unscaled() {
            let out = next::geometry::accordion_hover(&r)?;
            match next::state_fill_of(
                &r.expander.header(WidgetState::HOVER),
                "expander.header(HOVER).fill",
            )? {
                Some(fill) => {
                    stated += 1;
                    assert_eq!(out, StyleRefinement::default().bg(fill), "{at}");
                }
                None => {
                    unstated += 1;
                    assert_eq!(out, StyleRefinement::default(), "{at}");
                }
            }
        }
        assert!(stated > 0, "no preset states the expander's hover");
        // No bundled preset leaves the hovered expander's fill unstated
        // (0.7.2's did): the None side is the hover that `state_fill_of`
        // gives a part without the state's rule, here.
        if unstated == 0 {
            assert_eq!(accordion_hover_from(None), StyleRefinement::default());
        }
        Ok(())
    }

    /// What upstream's `TitleBar` paints for `title_bar` and `background`
    /// (`title_bar.rs:22-37`, at `:345-348`), written out again from the
    /// tokens it reads.
    fn upstream_bar(title_bar: gpui::Hsla, background: gpui::Hsla) -> gpui::Background {
        let (t, b) = (title_bar.to_rgb(), background.to_rgb());
        let mixed = gpui::Hsla::from(gpui::Rgba {
            r: t.r * 0.55 + b.r * 0.45,
            g: t.g * 0.55 + b.g * 0.45,
            b: t.b * 0.55 + b.b * 0.45,
            a: t.a * 0.55 + b.a * 0.45,
        });
        gpui::linear_gradient(
            180.,
            gpui::linear_color_stop(mixed, 0.),
            gpui::linear_color_stop(title_bar, 1.),
        )
    }

    /// Every bundled preset in both schemes at a text scale of 1, with its
    /// label, and the same theme resolved for an inactive window
    /// (`ThemeContext::window_active` false).
    fn next_with_inactive() -> Vec<(String, NextResolved, NextResolved)> {
        let mut cases = Vec::new();
        for &preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let at = format!("{preset:?}/{:?}", ctx.scheme);
                let mut inactive = ctx.clone();
                inactive.window_active = false;
                cases.push((
                    at,
                    NextTheme::preset(preset).resolve(&ctx),
                    NextTheme::preset(preset).resolve(&inactive),
                ));
            }
        }
        cases
    }

    /// Where the inactive pair is the active one -- the theme resolved for
    /// an active window given as the inactive one -- the inactive form draws
    /// what upstream draws for the active bar -- its gradient from the
    /// installed `title_bar` and `background` tokens -- under the active
    /// text colour, so the bar does not change on a focus change.
    #[test]
    fn an_inactive_bar_with_the_active_pair_is_the_active_bar() -> Mapped<()> {
        use gpui::Refineable as _;
        for (at, r) in next_unscaled() {
            let tc = next::theme_color(&r)?;
            let active =
                next::geometry::title_bar(&r)?.bg(upstream_bar(tc.title_bar, tc.background));
            let mut inactive = next::geometry::title_bar(&r)?;
            inactive.refine(&next::geometry::title_bar_inactive(&r, &r)?);
            assert_eq!(inactive, active, "{at}");
        }
        Ok(())
    }

    /// `title_bar_inactive` is the inactive window's title-bar pair,
    /// `window.title_bar(normal).fill` and `window.title(normal).color` of the
    /// theme resolved for an inactive window, the fill as upstream's gradient
    /// over the window's `window.frame(normal).fill`, and nothing else; the
    /// pair differs from the active one in some preset, or the builder would
    /// change nothing.
    #[test]
    fn title_bar_inactive_is_the_platforms_inactive_pair() -> Mapped<()> {
        let normal = WindowState::default();
        let bar = |t: &NextResolved| {
            next::fill(&t.window.title_bar(normal), "window.title_bar(normal).fill")
        };
        let title = |t: &NextResolved| {
            next::text_color(&t.window.title(normal), "window.title(normal).color")
        };
        let mut differs = 0usize;
        for (at, r, inactive) in next_with_inactive() {
            let window = next::fill(&r.window.frame(normal), "window.frame(normal).fill")?;
            assert_eq!(
                next::geometry::title_bar_inactive(&r, &inactive)?,
                StyleRefinement::default()
                    .bg(upstream_bar(bar(&inactive)?, window))
                    .text_color(title(&inactive)?),
                "{at}"
            );
            differs += usize::from(bar(&inactive)? != bar(&r)? || title(&inactive)? != title(&r)?);
        }
        assert!(
            differs > 0,
            "no preset's inactive title bar differs from its active one"
        );
        Ok(())
    }

    /// `combo_box_fill` is `combo_box.field(NONE).fill`, or for a disabled
    /// trigger `combo_box.field(DISABLED).fill` where a rule states it (the
    /// enabled fill where none does) and `combo_box.label(DISABLED).color`,
    /// faded by `combo_box.disabled_opacity`; it carries nothing else.
    #[test]
    fn combo_box_fill_is_the_platforms_in_either_state() -> Mapped<()> {
        let mut stated_disabled = 0usize;
        for (at, r) in next_unscaled() {
            let c = &r.combo_box;
            let rest = next::fill(&c.field(WidgetState::NONE), "combo_box.field(NONE).fill")?;
            assert_eq!(
                next::geometry::combo_box_fill(&r, false)?,
                StyleRefinement::default().bg(rest),
                "{at}: enabled, the fill alone"
            );
            let disabled = next::geometry::combo_box_fill(&r, true)?;
            let disabled_fill = next::state_fill_of(
                &c.field(WidgetState::DISABLED),
                "combo_box.field(DISABLED).fill",
            )?;
            assert_eq!(
                disabled.background,
                Some(disabled_fill.unwrap_or(rest).into()),
                "{at}: disabled fill"
            );
            assert_eq!(
                disabled.text.color,
                Some(next::text_color(
                    &c.label(WidgetState::DISABLED),
                    "combo_box.label(DISABLED).color"
                )?),
                "{at}: disabled text"
            );
            assert_eq!(
                disabled.opacity,
                Some(next::stated(
                    c.disabled_opacity,
                    "combo_box.disabled_opacity"
                )?),
                "{at}: disabled fade"
            );
            stated_disabled += usize::from(disabled_fill.is_some());
            let bare = StyleRefinement {
                background: None,
                opacity: None,
                text: Default::default(),
                ..disabled
            };
            assert_eq!(
                bare,
                StyleRefinement::default(),
                "{at}: only the fill, the text colour and the fade"
            );
        }
        assert!(
            stated_disabled > 0,
            "no preset states a disabled combo box fill"
        );
        Ok(())
    }

    /// `button_disabled` is `button.body(DISABLED).fill` where a rule states
    /// it (the fill at rest where none does), lettered in
    /// `button.label(DISABLED).color` and faded by `button.disabled_opacity`,
    /// with the border colour `button.body(DISABLED).stroke.color` where a
    /// rule states it, and carries nothing else.
    #[test]
    fn button_disabled_is_the_platforms_disabled_pair() -> Mapped<()> {
        let mut stated_fill = 0usize;
        for (at, r) in next_unscaled() {
            let b = &r.button;
            let body = b.body(WidgetState::DISABLED);
            let out = next::geometry::button_disabled(&r)?;
            let rest = next::fill(&b.body(WidgetState::NONE), "button.body(NONE).fill")?;
            let ruled = next::state_fill_of(&body, "button.body(DISABLED).fill")?;
            assert_eq!(
                out.background,
                Some(ruled.unwrap_or(rest).into()),
                "{at}: disabled fill"
            );
            assert_eq!(
                out.text.color,
                Some(next::text_color(
                    &b.label(WidgetState::DISABLED),
                    "button.label(DISABLED).color"
                )?),
                "{at}: disabled label"
            );
            assert_eq!(
                out.opacity,
                Some(next::stated(b.disabled_opacity, "button.disabled_opacity")?),
                "{at}: disabled fade"
            );
            assert_eq!(
                out.border_color,
                next::state_stroke_color(&body, "button.body(DISABLED).stroke.color")?,
                "{at}: disabled edge"
            );
            stated_fill += usize::from(ruled.is_some());
            let bare = StyleRefinement {
                background: None,
                text: Default::default(),
                opacity: None,
                border_color: None,
                ..out
            };
            assert_eq!(
                bare,
                StyleRefinement::default(),
                "{at}: only the pair, the edge and the fade"
            );
        }
        assert!(stated_fill > 0, "no preset states a disabled button fill");
        Ok(())
    }

    /// `button_checked` is `button.body(CHECKED).fill` and
    /// `button.label(CHECKED).color`, each where a rule states it for
    /// `CHECKED`, else unset: not the pressed pair the 0.7.2 builder stood in
    /// with (spec §10, rule 0a); with the border colour
    /// `button.body(CHECKED).stroke.color` where a rule states it, and
    /// nothing else.
    #[test]
    fn button_checked_is_the_platforms_checked_pair() -> Mapped<()> {
        let mut stated = 0usize;
        for (at, r) in next_unscaled() {
            let b = &r.button;
            let body = b.body(WidgetState::CHECKED);
            let out = next::geometry::button_checked(&r)?;
            let fill = next::state_fill_of(&body, "button.body(CHECKED).fill")?;
            assert_eq!(out.background, fill.map(Into::into), "{at}: checked fill");
            assert_eq!(
                out.text.color,
                next::state_text_color(
                    &b.label(WidgetState::CHECKED),
                    "button.label(CHECKED).color"
                )?,
                "{at}: checked label"
            );
            assert_eq!(
                out.border_color,
                next::state_stroke_color(&body, "button.body(CHECKED).stroke.color")?,
                "{at}: checked edge"
            );
            stated += usize::from(fill.is_some());
            let bare = StyleRefinement {
                background: None,
                text: Default::default(),
                border_color: None,
                ..out
            };
            assert_eq!(
                bare,
                StyleRefinement::default(),
                "{at}: only the pair and the edge"
            );
        }
        assert!(stated > 0, "no preset states a checked button fill");
        Ok(())
    }

    /// `toolbar_button_rest` keeps a tool button's padding box: under
    /// kde-breeze light, which states the toolbar's hover outline,
    /// `toolbar.button(HOVER).stroke.color`, each side is the stated 6 of
    /// `button.body(NONE)`'s padding less its stroke width, the border that
    /// wide and transparent, the fill transparent; under macos-tahoe, which
    /// states no outline, it sets no padding and no border, only the toolbar
    /// button's capsule (`a_macos_toolbar_button_takes_its_rest_and_disabled_capsule`).
    #[test]
    fn toolbar_button_rest_keeps_the_padding_box() -> Mapped<()> {
        let hover_outline = |r: &NextResolved| {
            next::state_stroke_color(
                &r.toolbar.button(WidgetState::HOVER),
                "toolbar.button(HOVER).stroke.color",
            )
        };
        let r = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let body = r.button.body(WidgetState::NONE);
        assert!(hover_outline(&r)?.is_some());
        assert_eq!(
            next::padding_of(&body),
            [Some(6.0); 4],
            "kde-breeze's stated button padding"
        );
        assert_eq!(
            next::fill_of(
                &r.toolbar.button(WidgetState::NONE),
                "toolbar.button(NONE).fill"
            )?,
            None,
            "kde-breeze states no toolbar button fill at rest"
        );
        let w = next::stroke_width(&body, "button.body(NONE).stroke.width")?;
        assert!(w > 0.0, "a border width of 0 would prove nothing");
        let out = next::geometry::toolbar_button_rest(&r)?;
        let inside = def(6.0 - w);
        assert_eq!(out.padding.top, inside, "top");
        assert_eq!(out.padding.right, inside, "right");
        assert_eq!(out.padding.bottom, inside, "bottom");
        assert_eq!(out.padding.left, inside, "left");
        assert_eq!(out.border_widths.top, abs(w));
        assert_eq!(out.border_widths.right, abs(w));
        assert_eq!(out.border_widths.bottom, abs(w));
        assert_eq!(out.border_widths.left, abs(w));
        assert_eq!(out.border_color, Some(Hsla::transparent_black()));
        assert_eq!(out.background, Some(Hsla::transparent_black().into()));

        let r = NextTheme::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
        assert!(hover_outline(&r)?.is_none());
        let out = next::geometry::toolbar_button_rest(&r)?;
        assert_eq!(out.padding, StyleRefinement::default().padding);
        assert_eq!(out.border_widths, StyleRefinement::default().border_widths);
        assert_eq!(out.border_color, None);
        Ok(())
    }

    /// `toolbar_button_checked` fills a checked toolbar button with
    /// `toolbar.button(CHECKED).fill` where a rule states it and letters it
    /// in `toolbar.button_label(CHECKED).color`, else
    /// `button.label(CHECKED).color`, where a rule states either; with no
    /// checked fill stated it fills with gpui-component's own selected
    /// ghost's, the flat button's pressed fill `secondary_active`, and sets
    /// no text colour: not the pressed fills and label the 0.7.2 builder
    /// stood in with (spec §10, rule 0a). windows-11, both schemes, and
    /// kde-breeze light state the checked fill and label.
    #[test]
    fn toolbar_button_checked_letters_in_the_checked_text() -> Mapped<()> {
        let (mut own_label, mut button_label, mut unlettered, mut own_fill) = (0, 0, 0, 0);
        for (at, r) in next_unscaled() {
            let fill = next::state_fill_of(
                &r.toolbar.button(WidgetState::CHECKED),
                "toolbar.button(CHECKED).fill",
            )?;
            let toolbar_text = next::state_text_color(
                &r.toolbar.button_label(WidgetState::CHECKED),
                "toolbar.button_label(CHECKED).color",
            )?;
            let text = match toolbar_text {
                Some(color) => Some(color),
                None => next::state_text_color(
                    &r.button.label(WidgetState::CHECKED),
                    "button.label(CHECKED).color",
                )?,
            };
            let (_, selected_ghost) = next::flat_button_states(&r)?;
            let out = next::geometry::toolbar_button_checked(&r)?;
            assert_eq!(
                out.background,
                Some(fill.unwrap_or(selected_ghost).into()),
                "{at}: fill"
            );
            assert_eq!(out.text.color, fill.and(text), "{at}: text");
            match (fill, toolbar_text, text) {
                (None, _, _) => own_fill += 1,
                (Some(_), Some(_), _) => own_label += 1,
                (Some(_), None, Some(_)) => button_label += 1,
                (Some(_), None, None) => unlettered += 1,
            }
        }
        for (preset, ctx) in [
            (Preset::Windows11, ThemeContext::light()),
            (Preset::Windows11, ThemeContext::dark()),
            (Preset::KdeBreeze, ThemeContext::light()),
        ] {
            let r = NextTheme::preset(preset).resolve(&ctx);
            let out = next::geometry::toolbar_button_checked(&r)?;
            assert!(
                out.text.color.is_some(),
                "{preset:?}/{:?}: states the checked fill and label",
                ctx.scheme
            );
        }
        assert!(own_fill > 0, "no preset leaves the checked fill unstated");
        assert!(
            own_label + button_label > 0,
            "no preset states a checked fill and label"
        );
        // Each arm of the label's fallback, where no bundled preset reaches it.
        let pick = |checked_text_color, background: Option<Hsla>| {
            toolbar_button_checked_from(&ToolbarChecked {
                button_checked_background: background,
                button_active_background: None,
                button_checked_border_color: None,
                checked_text_color,
                active_text_color: None,
                active_background: Some(Hsla::blue()),
            })
        };
        if unlettered == 0 {
            assert_eq!(
                pick(None, Some(Hsla::red())),
                StyleRefinement::default().bg(Hsla::red())
            );
        }
        if button_label == 0 || own_label == 0 {
            assert_eq!(
                pick(Some(Hsla::green()), Some(Hsla::red())),
                StyleRefinement::default()
                    .text_color(Hsla::green())
                    .bg(Hsla::red())
            );
        }
        Ok(())
    }

    /// A checked toolbar Button takes `toolbar.button(CHECKED).stroke.color`
    /// as its border colour where a rule states it (kde-breeze light), and no
    /// border colour where none does.
    #[test]
    fn toolbar_button_checked_takes_the_checked_pen() -> Mapped<()> {
        let pen_of = |r: &NextResolved| {
            next::state_stroke_color(
                &r.toolbar.button(WidgetState::CHECKED),
                "toolbar.button(CHECKED).stroke.color",
            )
        };
        let breeze = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        assert!(
            pen_of(&breeze)?.is_some(),
            "kde-breeze states the checked pen"
        );
        let (mut penned, mut bare) = (0usize, 0usize);
        for (at, r) in next_unscaled() {
            let pen = pen_of(&r)?;
            assert_eq!(
                next::geometry::toolbar_button_checked(&r)?.border_color,
                pen,
                "{at}: the checked pen"
            );
            penned += usize::from(pen.is_some());
            bare += usize::from(pen.is_none());
        }
        assert!(
            penned > 0 && bare > 0,
            "both arms must be exercised: {penned} with a pen, {bare} without"
        );
        Ok(())
    }

    /// Every bundled preset that states the toolbar's hover outline gives a
    /// checked toolbar button a fill: `toolbar_button_rest`'s transparent
    /// fill is replayed over the selected state, so `toolbar_button_checked`
    /// must have a fill to set, the stated one or gpui-component's selected
    /// ghost's.
    #[test]
    fn every_preset_with_a_toolbar_outline_states_its_checked_fill() -> Mapped<()> {
        let mut outlined = 0usize;
        for (at, r) in next_unscaled() {
            if next::state_stroke_color(
                &r.toolbar.button(WidgetState::HOVER),
                "toolbar.button(HOVER).stroke.color",
            )?
            .is_none()
            {
                continue;
            }
            outlined += 1;
            assert!(
                next::geometry::toolbar_button_checked(&r)?
                    .background
                    .is_some(),
                "{at}: a checked toolbar button would show no fill in gpui \
                 (toolbar_button_rest's transparent fill is replayed over the selected state)"
            );
        }
        assert!(
            outlined > 0,
            "no preset states the outline, so this proves nothing"
        );
        Ok(())
    }

    /// `default_button_rest` is the stated fill and frame: the default body's
    /// fill, `button.body(DEFAULT).fill` where a rule states it, framed in
    /// `button.body(DEFAULT).stroke.color` where a rule states it, else in
    /// `button.body(NONE).stroke.color`; `None` where no rule states the
    /// fill. kde-breeze light states the fill and the frame, adwaita light no
    /// fill.
    #[test]
    fn default_button_rest_is_the_stated_fill_and_frame() -> Mapped<()> {
        let (mut framed, mut unframed, mut none) = (0usize, 0usize, 0usize);
        for (at, r) in next_unscaled() {
            let b = &r.button;
            let default = b.body(WidgetState::DEFAULT);
            let fill = next::state_fill_of(&default, "button.body(DEFAULT).fill")?;
            let frame = next::state_stroke_color(&default, "button.body(DEFAULT).stroke.color")?;
            let border =
                next::stroke_color(&b.body(WidgetState::NONE), "button.body(NONE).stroke.color")?;
            let out = next::geometry::default_button_rest(&r)?;
            match fill {
                Some(fill) => {
                    assert_eq!(
                        out,
                        Some(
                            StyleRefinement::default()
                                .bg(fill)
                                .border_color(frame.unwrap_or(border))
                        ),
                        "{at}"
                    );
                    framed += usize::from(frame.is_some());
                    unframed += usize::from(frame.is_none());
                }
                None => {
                    none += 1;
                    assert_eq!(out, None, "{at}: no default fill");
                }
            }
        }
        let fill_of = |preset, ctx: &ThemeContext| {
            let r = NextTheme::preset(preset).resolve(ctx);
            next::state_fill_of(
                &r.button.body(WidgetState::DEFAULT),
                "button.body(DEFAULT).fill",
            )
        };
        assert!(
            fill_of(Preset::KdeBreeze, &ThemeContext::light())?.is_some(),
            "kde-breeze light states the fill"
        );
        assert_eq!(
            fill_of(Preset::Adwaita, &ThemeContext::light())?,
            None,
            "adwaita light"
        );
        assert!(framed > 0 && none > 0, "a framed and an unfilled preset");
        // The frame's fallback, where no bundled preset reaches it.
        if unframed == 0 {
            assert_eq!(
                default_button_rest_from(Some(Hsla::red()), None, Hsla::blue()),
                Some(
                    StyleRefinement::default()
                        .bg(Hsla::red())
                        .border_color(Hsla::blue())
                )
            );
        }
        Ok(())
    }

    /// `list_item_selected` letters a selected row in
    /// `list.item_label(SELECTED).color` and carries nothing else: upstream
    /// changes only a selected row's fill (`list/list_item.rs:257-264`), so
    /// its text stays the `foreground` set before the refinement (`:205` →
    /// `:209`), or [`list_item`]'s `list.item_label(NONE).color`, which the
    /// platforms' selected text differs from.
    #[test]
    fn a_selected_list_row_is_lettered_in_the_platforms_selection_colour() -> Mapped<()> {
        let mut differs = 0usize;
        for (at, r) in next_unscaled() {
            let selected = next::text_color(
                &r.list.item_label(WidgetState::SELECTED),
                "list.item_label(SELECTED).color",
            )?;
            let out = next::geometry::list_item_selected(&r)?;
            assert_eq!(out.text.color, Some(selected), "{at}: selected row text");
            let bare = StyleRefinement {
                text: Default::default(),
                ..out
            };
            assert_eq!(bare, StyleRefinement::default(), "{at}: only the text");
            differs += usize::from(
                selected
                    != next::text_color(
                        &r.list.item_label(WidgetState::NONE),
                        "list.item_label(NONE).color",
                    )?,
            );
        }
        assert!(
            differs > 0,
            "no preset's selected row text differs from its row text any more, \
             so this test proves nothing"
        );
        Ok(())
    }

    /// `link` carries the link's font, `link.label(NONE)`, its fill
    /// `link.container(NONE).fill`, and removes upstream's resting underline
    /// exactly where the label's stated decoration is none.
    #[test]
    fn a_link_is_underlined_exactly_where_the_platform_underlines_it() -> Mapped<()> {
        use native_theme::next::DecorationKind;
        let mut seen = [false, false];
        for (at, r) in next_unscaled() {
            let label = r.link.label(WidgetState::NONE);
            let out = next::geometry::link(&r)?;
            assert_next_text(&out, &r, &label, &at);
            assert_eq!(
                out.background,
                Some(
                    next::fill(
                        &r.link.container(WidgetState::NONE),
                        "link.container(NONE).fill"
                    )?
                    .into()
                ),
                "{at}: fill"
            );
            let underlined = label.decoration.kind == DecorationKind::Underline;
            let thickness = out.text.underline.as_ref().map(|u| u.thickness);
            if underlined {
                assert_eq!(thickness, None, "{at}: upstream's underline stands");
            } else {
                assert_eq!(thickness, Some(px(0.)), "{at}: no underline");
            }
            seen[usize::from(underlined)] = true;
        }
        assert_eq!(seen, [true, true], "both kinds of platform are compared");
        Ok(())
    }

    /// `input_height` is the height rule [`input`] applies, and nothing else
    /// of its refinement.
    #[test]
    fn input_height_is_the_height_rule_alone() -> Mapped<()> {
        let mut stated = NextStated::default();
        for (at, r, s) in next_cases() {
            let out = next::geometry::input_height(&r)?;
            let field = r.input.field(WidgetState::NONE);
            stated.height(&out, &r, field.min_size[1], s, "input_height");
            let full = next::geometry::input(&r)?;
            assert_eq!(out.size.height, full.size.height, "{at}");
            assert_eq!(out.min_size.height, full.min_size.height, "{at}");
            assert_eq!(out.text.line_height, full.text.line_height, "{at}");
            assert_eq!(out.padding, StyleRefinement::default().padding, "{at}");
            assert_eq!(out.text.font_size, None, "{at}");
            assert_eq!(
                out.border_widths,
                StyleRefinement::default().border_widths,
                "{at}"
            );
            assert_eq!(
                out.corner_radii,
                StyleRefinement::default().corner_radii,
                "{at}"
            );
        }
        stated.assert_each_compared();
        Ok(())
    }

    /// `menu_item`'s height where the theme states a least row height,
    /// `menu.item(NONE).min_size[1]`, and no exact one,
    /// `menu.item(NONE).max_size[1]`: kde-breeze's 29 as a least height and no
    /// fixed one; with an exact 30 stated too, the fixed 30 and no least
    /// height (a stated row height wins); adwaita's exact 32, no least height.
    #[test]
    fn menu_item_takes_the_least_row_height() -> Mapped<()> {
        use native_theme::next::{MenuRule, PartPatch};
        let item = |r: &NextResolved| {
            let item = r.menu.item(WidgetState::NONE);
            (item.max_size[1], item.min_size[1])
        };
        let mut r = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        assert_eq!(
            item(&r),
            (None, Some(29.)),
            "kde-breeze states a least menu row height of 29 and no fixed one"
        );
        let out = next::geometry::menu_item(&r)?;
        assert_eq!(out.min_size.height, len(29.), "kde-breeze: least height");
        assert_eq!(out.size.height, None, "kde-breeze: no fixed height");
        r.apply_patch(
            &ThemePatch::new().menu(
                MenuRule::new().item(
                    PartPatch::new()
                        .min_size([None, Some(30.)])
                        .max_size([None, Some(30.)]),
                ),
            ),
        );
        assert_eq!(item(&r), (Some(30.), Some(30.)), "the patch did not take");
        let out = next::geometry::menu_item(&r)?;
        assert_eq!(
            out.size.height,
            len(30.),
            "row height 30 stated too: height"
        );
        assert_eq!(
            out.min_size.height, None,
            "row height 30 stated too: no least height"
        );
        let r = NextTheme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        assert_eq!(item(&r).0, Some(32.), "adwaita states an exact 32");
        let out = next::geometry::menu_item(&r)?;
        assert_eq!(out.size.height, len(32.), "adwaita: its stated row height");
        assert_eq!(out.min_size.height, None, "adwaita: no least height");
        Ok(())
    }

    /// The row's inset as [`next::geometry::list_item`] reads it, the
    /// highlight's stated margin plus the row's stated padding per side.
    fn list_row_inset(r: &NextResolved) -> [Option<f32>; 4] {
        crate::next::builders::row_inset(
            &r.list.row(WidgetState::NONE),
            &r.list.highlight(WidgetState::NONE),
        )
    }

    #[test]
    fn menu_and_list_items_match_theme_values() -> Mapped<()> {
        let mut stated = NextStated::default();
        for (at, r, s) in next_cases() {
            let m = &r.menu;
            let item = m.item(WidgetState::NONE);
            let out = next::geometry::menu_item(&r)?;
            match (item.max_size[1], item.min_size[1]) {
                (None, Some(least)) => {
                    assert_eq!(
                        out.min_size.height,
                        len(least),
                        "{at}: menu_item: least height"
                    );
                    assert_eq!(out.size.height, None, "{at}: menu_item: no fixed height");
                }
                (exact, _) => stated.height(&out, &r, exact, s, "menu_item"),
            }
            stated.padding(&out, next::padding_of(&item), "menu_item");
            assert_eq!(out.gap.width, def(m.icon_text_gap), "{at}");
            assert_eq!(out.gap.height, None, "{at}: gap_x sets the column gap only");
            assert_next_text(&out, &r, &m.item_label(WidgetState::NONE), &at);

            let l = &r.list;
            let out = next::geometry::list_item(&r)?;
            stated.height(
                &out,
                &r,
                l.row(WidgetState::NONE).min_size[1],
                s,
                "list_item",
            );
            stated.padding(&out, list_row_inset(&r), "list_item");
            assert_next_text(&out, &r, &l.item_label(WidgetState::NONE), &at);
        }
        stated.assert_each_compared();
        Ok(())
    }

    #[test]
    fn tooltip_popover_status_bar_match_theme_values() -> Mapped<()> {
        use native_theme::next::PartStated;
        let mut stated = NextStated::default();
        let mut shadowed = [false, false];
        for (at, r, _) in next_cases() {
            let t = &r.tooltip;
            let panel = &t.panel;
            let out = next::geometry::tooltip(&r)?;
            // The width is the content element's, not the bubble's: a bubble
            // that states it clamps itself and not its text.
            assert_eq!(out.max_size.width, None, "{at}");
            let upstream = TOOLTIP_UPSTREAM_PX_REM * r.typography.body.size_px;
            let [_, right, _, left] = next::padding_of(panel);
            let w = next::stroke_width(panel, "tooltip.panel.stroke.width")?;
            assert_eq!(
                next::geometry::tooltip_content(&r)?.max_size.width,
                len(
                    (next::stated(panel.max_size[0], "tooltip.panel.max_size[0]")?
                        - left.unwrap_or(upstream)
                        - right.unwrap_or(upstream)
                        - 2.0 * w)
                        .max(0.0)
                ),
                "{at}"
            );
            stated.padding(&out, next::padding_of(panel), "tooltip");
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(panel, "tooltip.panel.corners")?.max(0.0)),
                "{at}"
            );
            assert_next_text(&out, &r, &t.text, &at);
            assert_eq!(
                out.background,
                Some(next::fill(panel, "tooltip.panel.fill")?.into()),
                "{at}: the tooltip's own fill, not the popover's"
            );
            assert_eq!(
                out.border_color,
                Some(next::stroke_color(panel, "tooltip.panel.stroke.color")?),
                "{at}"
            );
            assert_eq!(out.border_widths.top, abs(w), "{at}");
            let shadow = out.box_shadow.clone().unwrap_or_default();
            let upstreams = !panel.stated.contains(PartStated::SHADOWS);
            shadowed[usize::from(upstreams)] = true;
            assert_eq!(
                shadow.len(),
                if upstreams { TOOLTIP_SHADOW.len() } else { 0 },
                "{at}: the panel's shadows unstated, upstream's; stated as none, none"
            );
            assert!(
                shadow
                    .iter()
                    .all(|l| l.color == next::hsla(r.colors.shadow)),
                "{at}: the tooltip's shadow is not colors.shadow"
            );

            let p = &r.popover.panel;
            let out = next::geometry::popover(&r)?;
            stated.padding(&out, next::padding_of(p), "popover");
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(p, "popover.panel.corners")?.max(0.0)),
                "{at}"
            );
            assert_eq!(
                out.border_widths.top,
                abs(next::stroke_width(p, "popover.panel.stroke.width")?),
                "{at}"
            );
            assert_eq!(
                out.border_color,
                Some(next::stroke_color(p, "popover.panel.stroke.color")?),
                "{at}"
            );

            let sb = &r.status_bar;
            let out = next::geometry::status_bar(&r)?;
            stated.padding(&out, next::padding_of(&sb.bar), "status_bar");
            assert_next_text(&out, &r, &sb.label, &at);
        }
        stated.assert_each_compared();
        // Each arm of the shadow, where no bundled preset reaches it.
        if !shadowed[0] {
            assert_eq!(
                with_tooltip_shadow(StyleRefinement::default(), None).box_shadow,
                Some(Vec::new())
            );
        }
        assert!(
            shadowed[1],
            "no preset leaves the tooltip's shadows to upstream"
        );
        Ok(())
    }

    /// The gutter is the width the base layer installed, and only where the
    /// platform's scrollbars are not overlays, over every preset in both
    /// schemes; both sides have to occur, or the builder's condition is never
    /// exercised.
    #[test]
    fn the_scrollbar_gutter_is_the_installed_groove_where_bars_are_not_overlays() -> Mapped<()> {
        let (mut overlaid, mut embedded) = (0usize, 0usize);
        for (at, r) in next_unscaled() {
            let out = next::geometry::scrollbar_gutter(&r)?;
            if r.scrollbar.overlay_mode {
                overlaid += 1;
                assert_eq!(out.padding.right, None, "{at}: an overlay bar took width");
            } else {
                embedded += 1;
                assert_eq!(
                    out.padding.right,
                    Some(next::base_layer::scrollbar_geometry(&r)?.track_width.into()),
                    "{at}: the gutter is not the track width the base layer installed"
                );
            }
            // Nothing else: the gutter is one edge, not a layout.
            assert_eq!(out.padding.left, None, "{at}");
            assert_eq!(out.padding.top, None, "{at}");
            assert_eq!(out.padding.bottom, None, "{at}");
        }
        assert!(
            overlaid > 0 && embedded > 0,
            "every preset is on the same side of overlay_mode ({overlaid} overlaid, \
             {embedded} embedded), so one arm of the builder is never reached"
        );
        Ok(())
    }

    /// A builder carries the platform's text colour only where the colour
    /// reaches the text *and* upstream's state colours still win afterwards:
    /// upstream either sets a token of its own on the very element the
    /// refinement lands on and re-applies its state colours after it, or sets
    /// no colour on that element at all. Ten are checked here, over every
    /// preset in both schemes; [`input`] and [`text_area`] in
    /// `a_field_draws_its_text_in_the_platforms_input_colour`.
    ///
    /// The `assert_ne!` and the counts below are the reason the first three
    /// exist: each of those native colours differs from the token upstream
    /// would otherwise paint, so leaving the colour out left the widget
    /// labelled with a colour the platform did not state.
    ///
    /// The other seven -- `list_item`, `radio`, `select`, `title_bar`,
    /// `dialog_title`, `accordion_title`, `toolbar` -- get no such check: the
    /// colour is carried because nothing stands in its way -- upstream labels
    /// the first three with `foreground` one refinement earlier and mutes the
    /// disabled state on a child afterwards, an open accordion title with
    /// `foreground` and no disabled colour at all, and it labels the title
    /// bar, a dialog's title and a toolbar with nothing at all
    /// (`title_bar.rs:332-349`, `dialog/title.rs:39-46`,
    /// `toolbar.rs:243-257`) -- so where a theme states a colour of its own
    /// for one of them, the element is painted with it instead of silently
    /// keeping the window's.
    ///
    /// `checkbox` and `combobox` do not carry it although upstream paints them
    /// from `foreground` too: the route is blocked at the other end, which
    /// `checkbox_and_combobox_carry_no_colour_because_upstream_leaves_no_route`
    /// spells out.
    #[test]
    fn text_colour_is_the_platforms_wherever_upstream_would_override_it() -> Mapped<()> {
        let mut tooltip_differs = 0usize;
        let mut dialog_body_differs = 0usize;
        let normal = WindowState::default();
        for (at, r) in next_unscaled() {
            let ink = |text: &TextStyle, home| next::text_color(text, home).map(Some);
            let status = ink(&r.status_bar.label, "status_bar.label.color")?;
            assert_eq!(
                next::geometry::status_bar(&r)?.text.color,
                status,
                "{at}: status bar text"
            );
            let tip = ink(&r.tooltip.text, "tooltip.text.color")?;
            assert_eq!(
                next::geometry::tooltip(&r)?.text.color,
                tip,
                "{at}: tooltip text"
            );
            let body = ink(&r.dialog.body, "dialog.body.color")?;
            assert_eq!(
                next::geometry::dialog_description(&r)?.text.color,
                body,
                "{at}: dialog description text"
            );

            // The same mechanism, upstream's `foreground` one refinement
            // earlier and its disabled colour on a child afterwards:
            // `list/list_item.rs:205` -> `:209`, `radio.rs:220` -> `:231`
            // (child muted at `:261-262`) and `select.rs:573` -> `:580`
            // (through `input_style`, `input/input.rs:126`; the title child
            // re-mutes at `select.rs:511-513`).
            assert_eq!(
                next::geometry::list_item(&r)?.text.color,
                ink(
                    &r.list.item_label(WidgetState::NONE),
                    "list.item_label(NONE).color"
                )?,
                "{at}: list item text"
            );
            assert_eq!(
                next::geometry::radio(&r)?.text.color,
                ink(
                    &r.checkbox.label(WidgetState::NONE),
                    "checkbox.label(NONE).color"
                )?,
                "{at}: radio label text (platform-facts §2.5: the checkbox's)"
            );
            assert_eq!(
                next::geometry::select(&r)?.text.color,
                ink(
                    &r.combo_box.label(WidgetState::NONE),
                    "combo_box.label(NONE).color"
                )?,
                "{at}: select text"
            );
            // Upstream sets no colour on the bar at all
            // (`title_bar.rs:332-349`), so the route is open and nothing
            // is displaced.
            assert_eq!(
                next::geometry::title_bar(&r)?.text.color,
                ink(&r.window.title(normal), "window.title(normal).color")?,
                "{at}: title bar text"
            );
            assert_eq!(
                next::geometry::dialog_title(&r)?.text.color,
                ink(&r.dialog.title, "dialog.title.color")?,
                "{at}: dialog title text"
            );
            assert_eq!(
                next::geometry::accordion_title(&r)?.text.color,
                ink(
                    &r.expander.header_label(WidgetState::NONE),
                    "expander.header_label(NONE).color"
                )?,
                "{at}: accordion title text"
            );
            assert_eq!(
                next::geometry::toolbar(&r)?.text.color,
                ink(
                    &r.toolbar.button_label(WidgetState::NONE),
                    "toolbar.button_label(NONE).color"
                )?,
                "{at}: toolbar text"
            );

            // The two the route is blocked for; the guard below says why.
            assert_eq!(
                next::geometry::checkbox(&r)?.text.color,
                None,
                "{at}: checkbox label text must stay upstream's"
            );
            assert_eq!(
                next::geometry::combobox(&r)?.text.color,
                None,
                "{at}: combobox text must stay upstream's"
            );

            // What upstream paints without the refinement: muted_foreground
            // on the status bar (`status_bar.rs:95`) and on a dialog's
            // description (`dialog/description.rs:50`), popover_foreground
            // on a tooltip (`tooltip.rs:120`), which the connector fills from
            // `colors.window.foreground_muted` and `popover.text.color`.
            let muted = r.colors.window.foreground_muted.map(next::hsla);
            assert_ne!(
                status, muted,
                "{at}: status bar colour no longer differs from upstream's \
                 muted_foreground, so this builder's colour proves nothing"
            );
            dialog_body_differs += usize::from(body != muted);
            tooltip_differs += usize::from(tip != ink(&r.popover.text, "popover.text.color")?);
        }
        assert!(
            tooltip_differs > 0,
            "no preset states a tooltip colour of its own any more, so the \
             tooltip builder's colour proves nothing"
        );
        assert!(
            dialog_body_differs > 0,
            "no preset's dialog body colour differs from upstream's \
             muted_foreground any more, so the dialog builder's colour proves \
             nothing"
        );
        Ok(())
    }

    /// The combinations whose preset states a combo box text colour of its own,
    /// which gpui-component 0.9.1 gives no route for (Tier U): an iOS select's
    /// text is systemBlue (WebKit html.css@31adf9d1:1099).
    const STATED_COMBO_TEXT: [&str; 2] = ["Ios13/Light", "Ios13/Dark"];

    /// `geometry::checkbox` and `geometry::combobox` carry no colour although
    /// upstream paints both from `foreground`: the route is blocked past the
    /// element the refinement lands on. A `Checkbox::label` sits in a wrapper
    /// that sets `foreground` itself (`checkbox.rs:342-347`), so a carried
    /// colour never reaches it; and both widgets apply their disabled colour
    /// *before* the refinement (`checkbox.rs:263-267`, and
    /// `input_style(disabled, ..)` at `input/input.rs:120-124` feeding
    /// `combobox.rs:1009` -> `:1016`, whose selected-title branch `:603-609` sets
    /// no colour to re-mute with), so a carried colour would displace it.
    ///
    /// The run therefore also guards the preconditions: every preset states
    /// for both widgets exactly the colour upstream already paints there
    /// (`colors.window.foreground` -> `foreground`), so the two builders lose
    /// nothing today, except the combinations in [`STATED_COMBO_TEXT`].
    #[test]
    fn checkbox_and_combobox_carry_no_colour_because_upstream_leaves_no_route() -> Mapped<()> {
        for (at, r) in next_unscaled() {
            let window = r.colors.window.foreground.map(next::hsla);
            let checkbox_ink = next::text_color(
                &r.checkbox.label(WidgetState::NONE),
                "checkbox.label(NONE).color",
            )?;
            let combo_ink = next::text_color(
                &r.combo_box.label(WidgetState::NONE),
                "combo_box.label(NONE).color",
            )?;
            assert_eq!(
                next::geometry::checkbox(&r)?.text.color,
                None,
                "{at}: geometry::checkbox set a text colour; upstream's \
                 label wrapper paints `foreground` itself \
                 (checkbox.rs:342-347) so it cannot arrive, and the \
                 disabled hook (checkbox.rs:263-267) would take it instead \
                 of `muted_foreground`"
            );
            assert_eq!(
                next::geometry::combobox(&r)?.text.color,
                None,
                "{at}: geometry::combobox set a text colour; upstream \
                 applies the disabled `muted_foreground` before this \
                 refinement (input/input.rs:120-124 -> combobox.rs:1009 -> \
                 :1016), so it would displace the disabled colour"
            );
            assert_eq!(
                Some(checkbox_ink),
                window,
                "{at}: this preset states a checkbox label text colour \
                 that gpui-component 0.9.1 gives no route for \
                 (checkbox.rs:342-347) -- record it as a Tier U candidate; \
                 do NOT carry it in the builder, it would displace the \
                 disabled colour (checkbox.rs:263-267)"
            );
            if STATED_COMBO_TEXT.contains(&at.as_str()) {
                assert_ne!(
                    Some(combo_ink),
                    window,
                    "{at}: declared in STATED_COMBO_TEXT but no longer \
                     states a combo box text colour of its own -- remove \
                     it from the list"
                );
            } else {
                assert_eq!(
                    Some(combo_ink),
                    window,
                    "{at}: this preset states a combo box text colour that \
                     gpui-component 0.9.1 gives no route for \
                     (combobox.rs:1009 -> :1016) -- record it as a Tier U \
                     candidate; do NOT carry it in the builder, it would \
                     displace the disabled colour (input/input.rs:120-124)"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn dialog_family_matches_theme_values() -> Mapped<()> {
        let mut stated = NextStated::default();
        let normal = WindowState::default();
        for (at, r, _) in next_cases() {
            let d = &r.dialog;
            let panel = &d.panel;
            let out = next::geometry::dialog(&r)?;
            stated.padding(&out, next::padding_of(panel), "dialog");
            assert_eq!(out.min_size.width, panel.min_size[0].and_then(len), "{at}");
            assert_eq!(out.min_size.height, panel.min_size[1].and_then(len), "{at}");
            assert_eq!(out.max_size.height, panel.max_size[1].and_then(len), "{at}");
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(panel, "dialog.panel.corners")?.max(0.0)),
                "{at}"
            );
            assert_eq!(
                out.background,
                Some(next::fill(panel, "dialog.panel.fill")?.into()),
                "{at}"
            );
            assert_eq!(
                out.border_color,
                Some(next::stroke_color(panel, "dialog.panel.stroke.color")?),
                "{at}"
            );
            let title = next::geometry::dialog_title(&r)?;
            assert_eq!(
                title.text.color,
                Some(next::text_color(&d.title, "dialog.title.color")?),
                "{at}"
            );
            let footer = next::geometry::dialog_footer(&r)?;
            assert_eq!(footer.gap.width, def(d.button_gap), "{at}");
            assert_eq!(footer.gap.height, def(d.button_gap), "{at}");
            assert_next_text(&title, &r, &d.title, &at);
            assert_next_text(&next::geometry::dialog_description(&r)?, &r, &d.body, &at);
            assert_eq!(
                next::geometry::dialog_max_width(&r)?,
                panel.max_size[0].map(px),
                "{at}"
            );
            assert_next_text(
                &next::geometry::table(&r)?,
                &r,
                &r.list.item_label(WidgetState::NONE),
                &at,
            );
            assert_next_text(
                &next::geometry::title_bar(&r)?,
                &r,
                &r.window.title(normal),
                &at,
            );
        }
        stated.assert_each_compared();
        Ok(())
    }

    /// `list` fills the list view with `list.container(NONE).fill` in every
    /// preset and scheme: nothing upstream paints a list's fill.
    #[test]
    fn list_paints_the_list_background() -> Mapped<()> {
        for (at, r) in next_unscaled() {
            assert_eq!(
                next::geometry::list(&r)?.background,
                Some(
                    next::fill(
                        &r.list.container(WidgetState::NONE),
                        "list.container(NONE).fill"
                    )?
                    .into()
                ),
                "{at}"
            );
        }
        Ok(())
    }

    /// `editor` is the platform's line height and nothing else, in every
    /// preset and scheme: the Editor's font is the theme's mono font already.
    #[test]
    fn editor_carries_the_platforms_line_height_alone() -> Mapped<()> {
        for (at, r) in next_unscaled() {
            let out = next::geometry::editor(&r)?;
            assert_eq!(
                out.text.line_height,
                Some(relative(r.typography.line_height_multiplier)),
                "{at}"
            );
            let mut rest = out.clone();
            rest.text.line_height = None;
            assert_eq!(
                rest,
                StyleRefinement::default(),
                "{at}: more than the line height"
            );
        }
        Ok(())
    }

    /// The dialog's radius is its own, `dialog.panel.corners`, not the
    /// layout's large radius, `layout.corner_radius_lg`: adwaita is where the
    /// two differ, so it is the discriminating input.
    #[test]
    fn dialog_radius_is_the_dialogs_own() -> Mapped<()> {
        let r = NextTheme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        let own = next::radius(&r.dialog.panel, "dialog.panel.corners")?;
        assert_ne!(
            own, r.layout.corner_radius_lg,
            "adwaita no longer discriminates; pick another preset"
        );
        assert_eq!(next::geometry::dialog(&r)?.corner_radii.top_left, abs(own));
        Ok(())
    }

    /// A button nested in an input group keeps the platform's button radius;
    /// it sets nothing else, because the group sizes it to fit the field.
    #[test]
    fn input_group_button_carries_only_the_button_radius() -> Mapped<()> {
        for (at, r, _) in next_cases() {
            let out = next::geometry::input_group_button(&r)?;
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(
                    &r.button.body(WidgetState::NONE),
                    "button.body(NONE).corners"
                )?
                .max(0.0)),
                "{at}"
            );
            assert_eq!(out.size.height, None, "{at}");
            assert_eq!(out.min_size.width, None, "{at}");
            assert_eq!(out.padding.left, None, "{at}");
        }
        Ok(())
    }

    #[test]
    fn progress_group_box_accordion_match_theme_values() -> Mapped<()> {
        use native_theme::next::{PartStated, Stroke};
        let mut stated = NextStated::default();
        let (mut stroked_card, mut rounded_card) = (0usize, 0usize);
        for (at, r, _) in next_cases() {
            let track = r.progress_bar.track(WidgetState::NONE);
            let out = next::geometry::progress(&r)?;
            assert_eq!(
                out.size.height,
                len(next::stated(
                    track.min_size[1],
                    "progress_bar.track(NONE).min_size[1]"
                )?),
                "{at}"
            );
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(&track, "progress_bar.track(NONE).corners")?.max(0.0)),
                "{at}"
            );
            assert_eq!(
                out.min_size.width,
                len(next::stated(
                    track.min_size[0],
                    "progress_bar.track(NONE).min_size[0]"
                )?),
                "{at}"
            );

            let c = r.card.container(WidgetState::NONE);
            let out = next::geometry::group_box_content(&r)?;
            stated.padding(&out, next::padding_of(&c), "group_box_content");
            if c.stated.contains(PartStated::CORNERS) {
                rounded_card += 1;
                assert_eq!(
                    out.corner_radii.top_left,
                    abs(next::radius(&c, "card.container(NONE).corners")?.max(0.0)),
                    "{at}"
                );
            } else {
                assert_eq!(
                    out.corner_radii,
                    Default::default(),
                    "{at}: upstream's radius"
                );
            }
            if c.stated.contains(PartStated::STROKE) {
                stroked_card += 1;
                assert_eq!(
                    out.border_widths.top,
                    abs(next::stroke_width(&c, "card.container(NONE).stroke.width")?),
                    "{at}"
                );
                assert_eq!(
                    out.border_color,
                    Some(next::stroke_color(&c, "card.container(NONE).stroke.color")?),
                    "{at}"
                );
            } else {
                assert_eq!(
                    out.border_widths,
                    Default::default(),
                    "{at}: upstream's border"
                );
                assert_eq!(out.border_color, None, "{at}: upstream's border");
            }
            assert_eq!(
                out.background,
                Some(next::fill(&c, "card.container(NONE).fill")?.into()),
                "{at}"
            );

            let e = &r.expander;
            let title = next::geometry::accordion_title(&r)?;
            assert_eq!(
                title.size.height,
                len(next::stated(
                    e.header(WidgetState::NONE).min_size[1],
                    "expander.header(NONE).min_size[1]"
                )?),
                "{at}"
            );
            assert_eq!(
                title.text.color,
                Some(next::text_color(
                    &e.header_label(WidgetState::NONE),
                    "expander.header_label(NONE).color"
                )?),
                "{at}"
            );
            let container = e.container(WidgetState::NONE);
            let edge = StyleRefinement::default().border_color(next::stroke_color(
                &container,
                "expander.container(NONE).stroke.color",
            )?);
            let none = container.stated.contains(PartStated::STROKE)
                && matches!(container.stroke.prevailing(), Stroke::None);
            assert_eq!(
                next::geometry::accordion(&r)?,
                if none { edge.border(px(0.)) } else { edge },
                "{at}"
            );
        }
        stated.assert_each_compared();
        assert!(
            stroked_card > 0 && rounded_card > 0,
            "no preset states the card's stroke or corners"
        );
        Ok(())
    }

    #[test]
    fn checkbox_radio_select_match_theme_values() -> Mapped<()> {
        let mut stated = NextStated::default();
        for (at, r, s) in next_cases() {
            let c = &r.checkbox;
            let label = c.label(WidgetState::NONE);
            let out = next::geometry::checkbox(&r)?;
            assert_eq!(out.gap.width, def(c.label_gap), "{at}");
            assert_next_text(&out, &r, &label, &at);
            // platform-facts §2.5: radio metrics are the checkbox's.
            let radio = next::geometry::radio(&r)?;
            assert_eq!(radio.gap.width, def(c.label_gap), "{at}");
            assert_next_text(&radio, &r, &label, &at);

            let cb = &r.combo_box;
            let field = cb.field(WidgetState::NONE);
            // Beside a stated arrow column the right side is upstream's (D2,
            // `select_and_combobox_leave_the_right_side_beside_an_arrow_column`).
            let [top, right, bottom, left] = next::padding_of(&field);
            let p = match cb.arrow_area_width {
                Some(_) => [top, None, bottom, left],
                None => [top, right, bottom, left],
            };
            let min_width = len(next::stated(
                field.min_size[0],
                "combo_box.field(NONE).min_size[0]",
            )?);
            let edge = abs(next::stroke_width(
                &field,
                "combo_box.field(NONE).stroke.width",
            )?);
            let out = next::geometry::select(&r)?;
            stated.height(&out, &r, field.min_size[1], s, "select");
            stated.padding(&out, p, "select");
            assert_eq!(out.min_size.width, min_width, "{at}");
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(&field, "combo_box.field(NONE).corners")?.max(0.0)),
                "{at}"
            );
            assert_next_text(&out, &r, &cb.label(WidgetState::NONE), &at);
            // The trigger's edge is `combo_box.field(NONE).stroke.width`, over
            // upstream's `border_1` (`select.rs:569`, `combobox.rs:1005`).
            assert_eq!(out.border_widths.top, edge, "{at}");
            let combobox = next::geometry::combobox(&r)?;
            assert_eq!(combobox.border_widths.top, edge, "{at}");
            assert_eq!(combobox.min_size.width, min_width, "{at}");
            stated.height(&combobox, &r, field.min_size[1], s, "combobox");
            stated.padding(&combobox, p, "combobox");
        }
        stated.assert_each_compared();
        Ok(())
    }

    /// D2: where `combo_box.arrow_area_width` is stated, the right side is
    /// measured to an arrow column gpui's triggers do not have, so neither
    /// builder sets it and upstream's own right padding stands; the other
    /// sides are the stated ones. Without the column, the right side is
    /// stated to the text and set.
    #[test]
    fn select_and_combobox_leave_the_right_side_beside_an_arrow_column() -> Mapped<()> {
        for preset in [Preset::KdeBreeze, Preset::Windows11] {
            let mut r = NextTheme::preset(preset).resolve(&ThemeContext::light());
            assert!(
                r.combo_box.arrow_area_width.is_some(),
                "{preset:?} no longer states an arrow column; pick another preset"
            );
            let p = next::padding_of(&r.combo_box.field(WidgetState::NONE));
            let [top, right, bottom, left] = p;
            assert!(
                right.is_some(),
                "{preset:?} no longer states a right side; pick another preset"
            );
            for (what, out) in [
                ("select", next::geometry::select(&r)?),
                ("combobox", next::geometry::combobox(&r)?),
            ] {
                assert_eq!(out.padding.right, None, "{preset:?} {what}: right");
                assert_eq!(out.padding.top, side(top), "{preset:?} {what}: top");
                assert_eq!(
                    out.padding.bottom,
                    side(bottom),
                    "{preset:?} {what}: bottom"
                );
                assert_eq!(out.padding.left, side(left), "{preset:?} {what}: left");
            }
            r.combo_box.arrow_area_width = None;
            for (what, out) in [
                ("select", next::geometry::select(&r)?),
                ("combobox", next::geometry::combobox(&r)?),
            ] {
                let what = format!("{preset:?} {what} without the column");
                assert!(assert_sides(&out, p, &what) > 0, "{what}: no side stated");
            }
        }
        Ok(())
    }

    #[test]
    fn size_helpers_use_theme_values() -> Mapped<()> {
        for (at, r, _) in next_cases() {
            assert_eq!(
                next::geometry::spinner_size(&r)?,
                Size::Size(px(r.spinner.diameter)),
                "{at}"
            );
            let is = &r.icons.sizes;
            let icon = |v: Option<f32>, home| next::stated(v, home).map(|v| Size::Size(px(v)));
            assert_eq!(
                next::geometry::icon_size_toolbar(&r)?,
                Size::Size(px(r.toolbar.button_icon(WidgetState::NONE).size)),
                "{at}"
            );
            assert_eq!(
                next::geometry::icon_size_small(&r)?,
                icon(is.small, "icons.sizes.small")?,
                "{at}"
            );
            assert_eq!(
                next::geometry::icon_size_large(&r)?,
                icon(is.large, "icons.sizes.large")?,
                "{at}"
            );
            assert_eq!(
                next::geometry::icon_size_dialog(&r)?,
                icon(is.dialog, "icons.sizes.dialog")?,
                "{at}"
            );
            assert_eq!(
                next::geometry::icon_size_panel(&r)?,
                icon(is.panel, "icons.sizes.panel")?,
                "{at}"
            );
        }
        Ok(())
    }

    /// Over every preset in both schemes: the row is the model's toolbar bar,
    /// `toolbar.bar(NONE)`, lettered in `toolbar.button_label(NONE)`, with the
    /// bar's height, `min_size[1]`, as a floor rather than a fixed height, and
    /// only where it is stated (KDE's toolbar sizes to its content,
    /// platform-facts §2.13), the minimum reset to `auto` where it is not,
    /// and its bottom edge the bar's stroke, on no other side.
    #[test]
    fn toolbar_carries_the_models_toolbar() -> Mapped<()> {
        let mut stated = 0usize;
        for (at, r) in next_unscaled() {
            let t = &r.toolbar;
            let bar = t.bar(WidgetState::NONE);
            let label = t.button_label(WidgetState::NONE);
            let out = next::geometry::toolbar(&r)?;
            assert_eq!(
                out.min_size.height,
                Some(bar.min_size[1].map_or(gpui::Length::Auto, |h| px(h).into())),
                "{at}: bar height"
            );
            assert_eq!(
                out.size.height,
                Some(gpui::Length::Auto),
                "{at}: the toolbar's height is its content's, the bar height a floor"
            );
            assert_eq!(out.gap.width, t.item_gap.and_then(def), "{at}: item gap");
            stated += assert_sides(&out, next::padding_of(&bar), &at);
            assert_eq!(
                out.background,
                Some(next::fill(&bar, "toolbar.bar(NONE).fill")?.into()),
                "{at}: background"
            );
            assert_next_text(&out, &r, &label, &at);
            assert_eq!(
                out.text.color,
                Some(next::text_color(
                    &label,
                    "toolbar.button_label(NONE).color"
                )?),
                "{at}: text colour"
            );
            let edge = StyleRefinement::default().border_b(px(next::stroke_width(
                &bar,
                "toolbar.bar(NONE).stroke.width",
            )?));
            assert_eq!(out.border_widths, edge.border_widths, "{at}: bottom edge");
            assert_eq!(
                out.border_color,
                Some(next::stroke_color(&bar, "toolbar.bar(NONE).stroke.color")?),
                "{at}: edge colour"
            );
        }
        assert!(
            stated > 0,
            "no preset states a toolbar padding side, so the builder's padding \
             was compared with nothing"
        );
        Ok(())
    }

    /// `icon_size_toolbar` is the toolbar button's icon size,
    /// `toolbar.button_icon(NONE).size`, over the bundled presets; the second
    /// half states a toolbar-specific one apart from `icons.sizes.toolbar` and
    /// checks the helper follows the toolbar, not the default.
    #[test]
    fn icon_size_toolbar_reads_the_toolbar() -> Mapped<()> {
        use native_theme::next::{IconPatch, ToolbarRule};
        for (at, mut r) in next_unscaled() {
            let size = |r: &NextResolved| r.toolbar.button_icon(WidgetState::NONE).size;
            assert_eq!(
                next::geometry::icon_size_toolbar(&r)?,
                Size::Size(px(size(&r))),
                "{at}"
            );
            let own = next::stated(r.icons.sizes.toolbar, "icons.sizes.toolbar")? + 8.0;
            r.apply_patch(
                &ThemePatch::new()
                    .toolbar(ToolbarRule::new().button_icon(IconPatch::new().size(own))),
            );
            assert_eq!(size(&r), own, "{at}: the patch did not take");
            assert_eq!(
                next::geometry::icon_size_toolbar(&r)?,
                Size::Size(px(own)),
                "{at}: a toolbar icon size of its own"
            );
        }
        Ok(())
    }

    #[test]
    fn layout_accessors_pass_through_option() -> Mapped<()> {
        let mut r = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let l = r.layout.clone();
        assert_eq!(next::geometry::widget_gap(&r)?, l.widget_gap.map(px));
        assert_eq!(
            next::geometry::container_margin(&r)?,
            l.container_margin.map(px)
        );
        assert_eq!(next::geometry::window_margin(&r)?, l.window_margin.map(px));
        assert_eq!(next::geometry::section_gap(&r)?, l.section_gap.map(px));
        assert!(
            next::geometry::widget_gap(&r)?.is_some(),
            "static presets define all four keys (§1.3)"
        );
        r.layout.widget_gap = None;
        assert_eq!(next::geometry::widget_gap(&r)?, None);
        Ok(())
    }

    /// Every builder that pads sets the sides the theme states and leaves the
    /// others unset, so the receiving widget keeps its own padding there: a
    /// part with a stated zero, a stated side and two unstated ones reads as
    /// such ([`next::padding_of`]), [`padding`], through which every builder
    /// sets them, sets those two alone, and the panels a theme holds as one
    /// part each -- the tooltip's, the popover's, the status bar's and the
    /// dialog's -- are built so; a part a theme holds as rules cannot be
    /// stated on some sides alone, so the builders of one (`button`, `input`,
    /// `menu_item`, `list_item`, `group_box_content`, `select`, `combobox`,
    /// `toolbar`) are checked at the `_from` half each hands
    /// [`next::padding_of`]'s sides to.
    #[test]
    fn each_padding_builder_leaves_unstated_sides_unset() -> Mapped<()> {
        use native_theme::next::{PartStated, PartStyle};
        let partly = |part: &mut PartStyle| {
            part.stated = part.stated.difference(
                PartStated::PADDING_TOP
                    | PartStated::PADDING_RIGHT
                    | PartStated::PADDING_BOTTOM
                    | PartStated::PADDING_LEFT,
            ) | PartStated::PADDING_TOP
                | PartStated::PADDING_LEFT;
            part.padding.top = 0.0;
            part.padding.left = 7.0;
        };
        let assert_partly = |out: &StyleRefinement, what: &str| {
            assert_eq!(out.padding.top, def(0.0), "{what}: a stated zero is set");
            assert_eq!(out.padding.left, def(7.0), "{what}: a stated side is set");
            assert_eq!(out.padding.right, None, "{what}: an unstated side is set");
            assert_eq!(out.padding.bottom, None, "{what}: an unstated side is set");
        };
        let mut part = PartStyle::default();
        partly(&mut part);
        assert_eq!(next::padding_of(&part), [Some(0.0), None, None, Some(7.0)]);
        assert_partly(
            &padding(StyleRefinement::default(), next::padding_of(&part)),
            "padding",
        );
        let mut r = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
        partly(&mut r.tooltip.panel);
        partly(&mut r.popover.panel);
        partly(&mut r.status_bar.bar);
        partly(&mut r.dialog.panel);
        assert_partly(&next::geometry::tooltip(&r)?, "tooltip");
        assert_partly(&next::geometry::popover(&r)?, "popover");
        assert_partly(&next::geometry::status_bar(&r)?, "status_bar");
        assert_partly(&next::geometry::dialog(&r)?, "dialog");
        let sides = next::padding_of(&part);
        let label = r.button.label(WidgetState::NONE);
        let font = crate::next::uncoloured_font(&label, "button.label(NONE)")?;
        let lh = r.typography.line_height_multiplier;
        let ink = Hsla::black();
        let field = FieldFrame {
            min_height: None,
            padding: sides,
            radius: 1.0,
            border_width: 1.0,
        };
        let combo = ComboFrame {
            field: FieldFrame { ..field },
            arrow_area: false,
            min_width: 1.0,
        };
        for (what, out) in [
            (
                "button",
                button_from(&ButtonFrame {
                    line_height: lh,
                    text_scale: 1.0,
                    min_width: 1.0,
                    min_height: None,
                    padding: sides,
                    radius: 1.0,
                    border_width: 1.0,
                    border_color: ink,
                    weight: label.weight,
                }),
            ),
            ("input", input_from(&field, &font, lh, 1.0)),
            (
                "menu_item",
                menu_item_from(
                    &MenuRow {
                        row_height: None,
                        min_row_height: None,
                        padding: sides,
                        icon_text_gap: 1.0,
                    },
                    &font,
                    lh,
                    1.0,
                ),
            ),
            ("list_item", list_item_from(None, sides, &font, lh, 1.0)),
            (
                "group_box_content",
                group_box_content_from(&CardFrame {
                    padding: sides,
                    radius: None,
                    border_width: None,
                    border_color: None,
                    background: ink,
                }),
            ),
            ("select", select_from(&combo, &font, lh, 1.0)),
            ("combobox", combobox_from(&combo, &font, lh, 1.0)),
            (
                "toolbar",
                toolbar_from(
                    &ToolbarFrame {
                        bar_height: None,
                        item_gap: None,
                        padding: sides,
                        background: ink,
                        border_width: 1.0,
                        border_color: ink,
                    },
                    &font,
                    lh,
                ),
            ),
        ] {
            assert_partly(&out, what);
        }
        Ok(())
    }

    /// The multi-line field's root pads by the rest of each stated side past
    /// the editor padding upstream gives a Textarea (`Size::Medium`: 10
    /// across, 8 down), nothing below it, and leaves an unstated side unset.
    #[test]
    fn the_text_area_pads_the_root_by_the_rest_of_each_side() -> Mapped<()> {
        let r = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let field = r.text_area.field(WidgetState::NONE);
        let text = r.input.text(WidgetState::NONE);
        let out = text_area_from(
            &FieldFrame {
                min_height: None,
                padding: [Some(5.0), None, Some(9.0), Some(12.0)],
                radius: next::radius(&field, "text_area.field(NONE).corners")?,
                border_width: next::stroke_width(&field, "text_area.field(NONE).stroke.width")?,
            },
            &crate::next::uncoloured_font(&text, "input.text(NONE)")?,
            r.typography.line_height_multiplier,
        );
        assert_eq!(out.padding.top, def(0.0), "5 down, below the editor's 8");
        assert_eq!(out.padding.bottom, def(1.0), "9 down: 9 − 8");
        assert_eq!(out.padding.left, def(2.0), "12 across: 12 − 10");
        assert_eq!(out.padding.right, None, "an unstated side is upstream's");
        Ok(())
    }

    /// Without a stated bar height, `toolbar.bar(NONE).min_size[1]`, the
    /// minimum is reset to `auto`, so the bar is its content's height,
    /// whatever upstream's `Toolbar` sets.
    #[test]
    fn toolbar_resets_the_min_height_without_a_bar_height() -> Mapped<()> {
        use native_theme::next::{PartPatch, ToolbarRule};
        let Some((at, mut r)) = next_unscaled()
            .into_iter()
            .find(|(_, r)| r.toolbar.bar(WidgetState::NONE).min_size[1].is_none())
        else {
            return Err(next::Unmapped("a preset with no toolbar bar height"));
        };
        r.toolbar.item_gap = None;
        let out = next::geometry::toolbar(&r)?;
        assert_eq!(out.min_size.height, Some(gpui::Length::Auto), "{at}");
        assert_eq!(out.size.height, Some(gpui::Length::Auto), "{at}");
        assert_eq!(
            out.gap.width, None,
            "{at}: an unstated gap is the row's own"
        );
        r.apply_patch(
            &ThemePatch::new()
                .toolbar(ToolbarRule::new().bar(PartPatch::new().min_size([None, Some(40.0)]))),
        );
        assert_eq!(
            next::geometry::toolbar(&r)?.min_size.height,
            len(40.0),
            "{at}"
        );
        Ok(())
    }

    /// A menu item and a list row whose theme states no row height leave
    /// the height unset, at the platform's line height; a stated one is set.
    #[test]
    fn menu_and_list_items_leave_height_unset_without_a_row_height() -> Mapped<()> {
        use native_theme::next::{ListRule, MenuRule, PartPatch};
        let menu_unstated = |r: &NextResolved| {
            let item = r.menu.item(WidgetState::NONE);
            item.max_size[1].is_none() && item.min_size[1].is_none()
        };
        let list_unstated = |r: &NextResolved| r.list.row(WidgetState::NONE).min_size[1].is_none();
        let (mut menus, mut lists) = (0usize, 0usize);
        for (at, mut r) in next_unscaled() {
            let checks = [
                (menu_unstated(&r), next::geometry::menu_item(&r)?),
                (list_unstated(&r), next::geometry::list_item(&r)?),
            ];
            for (_, out) in checks.iter().filter(|(unstated, _)| *unstated) {
                assert_eq!(out.size.height, None, "{at}");
                assert_eq!(out.min_size.height, None, "{at}");
                assert_eq!(
                    out.text.line_height,
                    Some(relative(r.typography.line_height_multiplier)),
                    "{at}"
                );
            }
            menus += usize::from(menu_unstated(&r));
            lists += usize::from(list_unstated(&r));
            r.apply_patch(
                &ThemePatch::new()
                    .menu(
                        MenuRule::new().item(
                            PartPatch::new()
                                .min_size([None, Some(22.0)])
                                .max_size([None, Some(22.0)]),
                        ),
                    )
                    .list(ListRule::new().row(PartPatch::new().min_size([None, Some(24.0)]))),
            );
            assert_eq!(
                next::geometry::menu_item(&r)?.size.height,
                len(22.0),
                "{at}"
            );
            assert_eq!(
                next::geometry::list_item(&r)?.size.height,
                len(24.0),
                "{at}"
            );
        }
        assert!(
            menus > 0 && lists > 0,
            "no preset leaves a menu row ({menus}) or a list row ({lists}) unsized"
        );
        Ok(())
    }

    /// An unstated tooltip side is upstream's `px_2`, 0.5 rem at the rem this
    /// connector installs (`typography.body.size_px`, which the text scale
    /// has scaled); a stated side is the platform's.
    #[test]
    fn tooltip_content_uses_upstreams_rem_padding_for_an_unstated_side() -> Mapped<()> {
        use native_theme::next::PartStated;
        for s in [1.0, 2.0] {
            let mut r = NextTheme::preset(Preset::KdeBreeze)
                .resolve(&ThemeContext::dark().with_text_scale(s));
            assert_eq!(r.context.text_scale, s, "the resolved text scale");
            let panel = &mut r.tooltip.panel;
            panel.stated = panel.stated.difference(
                PartStated::PADDING_TOP | PartStated::PADDING_RIGHT | PartStated::PADDING_BOTTOM,
            ) | PartStated::PADDING_LEFT;
            panel.padding.left = 3.0;
            let max = next::stated(panel.max_size[0], "tooltip.panel.max_size[0]")?;
            let w = next::stroke_width(panel, "tooltip.panel.stroke.width")?;
            let rem = r.typography.body.size_px;
            assert_eq!(
                next::geometry::tooltip_content(&r)?.max_size.width,
                len(max - 3.0 - 0.5 * rem - 2.0 * w),
                "at s = {s}"
            );
        }
        Ok(())
    }

    /// At s <= 1 the stated height is exact; above 1 it is a floor and the
    /// height is laid out. The boundary is exactly 1. windows-11 states a
    /// button height (kde-breeze leaves it to the toolkit).
    #[test]
    fn the_height_rule_switches_above_a_text_scale_of_one() -> Mapped<()> {
        for (s, laid_out) in [(0.5, false), (1.0, false), (1.01, true), (2.0, true)] {
            let r = NextTheme::preset(Preset::Windows11)
                .resolve(&ThemeContext::light().with_text_scale(s));
            assert_eq!(r.context.text_scale, s, "the resolved text scale");
            assert!(
                r.button.body(WidgetState::NONE).min_size[1].is_some(),
                "windows-11 no longer states a button height; pick another preset"
            );
            let out = next::geometry::button(&r)?;
            assert_eq!(
                out.size.height == Some(Length::Auto),
                laid_out,
                "at s = {s}: {:?}",
                out.size.height
            );
        }
        Ok(())
    }

    /// A family and a style stated for the menu item's label, the toolbar
    /// button's label and the window title, whose only receivers are
    /// [`menu_item`], [`toolbar`] and [`title_bar`]: each carries both, the
    /// family through the path the installed theme's own takes. The window
    /// title takes no rule, so its family and style are the system's title
    /// bar font (`SystemOverrides::title_bar_font`), which kde-breeze lays
    /// over its body text.
    #[test]
    fn the_builders_carry_a_stated_family_and_style() -> Mapped<()> {
        use native_theme::next::{FontStyle, MenuRule, OsFont, SystemOverrides, ToolbarRule};
        let family: std::sync::Arc<str> = std::sync::Arc::from("Noto Serif");
        let mut system = SystemOverrides::default();
        system.title_bar_font = Some(OsFont::new(
            Some(family.clone()),
            None,
            None,
            Some(FontStyle::Italic),
            None,
        ));
        let mut r = NextTheme::preset(Preset::KdeBreeze)
            .with_system_overrides(system)
            .resolve(&ThemeContext::light());
        let italic = TextPatch::new()
            .family(family.clone())
            .style(FontStyle::Italic);
        r.apply_patch(
            &ThemePatch::new()
                .menu(MenuRule::new().item_label(italic.clone()))
                .toolbar(ToolbarRule::new().button_label(italic)),
        );
        let title = r.window.title(WindowState::default());
        assert_eq!(
            (&title.family, title.style),
            (&family, FontStyle::Italic),
            "the system's title bar font did not reach the title"
        );
        for (what, out) in [
            ("menu_item", next::geometry::menu_item(&r)?),
            ("toolbar", next::geometry::toolbar(&r)?),
            ("title_bar", next::geometry::title_bar(&r)?),
        ] {
            assert_eq!(
                out.text.font_family,
                Some(crate::font_family(&family)),
                "{what}: family"
            );
            assert_eq!(
                out.text.font_style,
                Some(gpui::FontStyle::Italic),
                "{what}: style"
            );
        }
        Ok(())
    }
}
