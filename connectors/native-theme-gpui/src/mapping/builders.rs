//! The `geometry` builders, and the values the connector feeds its
//! `variants` with, from the 0.8.0 model: each
//! reads what its 0.7.2 builder read, at its home in the table of homes, and
//! hands it to the [`crate::toolkit::geometry`] function that builder handed it to.
//!
//! The text sizes are the model's, which the theme's text scale has already
//! scaled; the control-height rule takes that scale from the theme's
//! context, where the 0.7.2 builders took it from the accessibility
//! preferences.

use gpui::{Hsla, Pixels, StyleRefinement, Styled as _, px};
use gpui_component::Size;
use gpui_component::dialog::DialogEntrance;
use native_theme::{
    ButtonQuery, DecorationKind, DialogEntranceStyle, DialogPlacement, IconStated, IconStyle,
    PartStated, PartStyle, ResolvedTheme, Stroke, TextStated, TextStyle, WidgetState,
};

use super::{
    Mapped, Unmapped, fill, fill_of, flat_button_states, font, hsla, icon_color, line_of,
    normal_window, padding_of, radius, radius_of, scrollbar_geometry, shadows_of, state_fill_of,
    state_stroke_color, state_text_color, stated, stated_line, stroke_sides, stroke_width_of,
    text_color, text_color_of, text_size, theme_color, uncoloured_font,
};
use crate::toolkit::geometry;
use crate::toolkit::variants::{DefaultButtonStates, ToolbarButtonStates};

/// `defaults.line_height`'s home.
fn line_height(r: &ResolvedTheme) -> f32 {
    r.typography.line_height_multiplier
}

/// [`super::geometry::button`]. `button.min_height` is the body's minimum
/// height, which a theme may leave unstated (issue #4, Z1): the button keeps
/// the toolkit's own height, or grows around a top or bottom padding the
/// theme states (`geometry::button_from`).
pub(crate) fn button(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let body = r.button.body(WidgetState::NONE);
    let label = r.button.label(WidgetState::NONE);
    if !label.stated.contains(TextStated::WEIGHT) {
        return Err(Unmapped("button.label(NONE).weight"));
    }
    Ok(geometry::button_from(&geometry::ButtonFrame {
        line_height: line_height(r),
        line: stated_line(&label),
        min_width: body.min_size[0],
        min_height: least_height(&body, &label),
        padding: padding_of(&body),
        radius: radius(&body, "button.body(NONE).corners")?,
        border: line_of(&body, "button.body(NONE).stroke.color"),
        weight: label.weight,
        margin: button_body_stated_margin(r)?,
    }))
}

/// [`super::geometry::button_label`].
pub(crate) fn button_label(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let label = r.button.label(WidgetState::NONE);
    Ok(geometry::text(
        StyleRefinement::default(),
        &uncoloured_font(&label, "button.label(NONE)")?,
        line_height(r),
    ))
}

/// [`super::geometry::toggle`].
pub(crate) fn toggle(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    button_label(r)
}

/// [`super::geometry::button_disabled`], and the border colour
/// `button.body(DISABLED).stroke.color` where a rule states it for `DISABLED`
/// (module doc of `next`), else unset, so [`button`]'s border at rest, which
/// upstream replays over its disabled style, stands (0.8.0 spec §10, rule 0).
pub(crate) fn button_disabled(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let b = &r.button;
    let disabled = b.body(WidgetState::DISABLED);
    let own = fill(&disabled, "button.body(DISABLED).fill")?;
    let rest = fill(&b.body(WidgetState::NONE), "button.body(NONE).fill")?;
    let text = text_color(
        &b.label(WidgetState::DISABLED),
        "button.label(DISABLED).color",
    )?;
    let opacity = stated(b.disabled_opacity, "button.disabled_opacity")?;
    let text = faded_label(r, text, [own, rest], opacity);
    let style = geometry::button_disabled_from(Some(own), rest, text, opacity);
    Ok(
        match state_stroke_color(&disabled, "button.body(DISABLED).stroke.color") {
            Some(pen) => style.border_color(pen),
            None => style,
        },
    )
}

/// [`super::geometry::button_checked`]: `button.checked_text_color` and
/// `button.checked_background`, soft options, where a rule states them for
/// `CHECKED` (module doc of `next`), else unset, so gpui-component's own
/// selected label and fill stand (gpui-component 0.10.0 `button/button.rs`,
/// `ButtonVariant::selected`): never the pressed pair the 0.7.2 path stands
/// in with, `button.active_text_color` and `button.active_background`, since
/// which state looks like which is the theme's to state (0.8.0 spec §10, rule 0a).
/// The border colour is `button.body(CHECKED).stroke.color` where a rule
/// states it for `CHECKED` (no line, transparent, where it states none),
/// at [`button`]'s width, else unset, so [`button`]'s border at rest, which
/// upstream replays over its selected style, stands (0.8.0 spec §10, rule 0).
/// Where that stroke's stated width is not [`button`]'s, which gpui-component keeps for a
/// selected Button, `button.body(CHECKED).stroke.width` is not mapped (0.8.0 spec §10, rule 4): gpui's
/// border, unlike iced's, takes layout space (gpui-fast 0.1.16 `src/taffy.rs`, `to_taffy`).
pub(crate) fn button_checked(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let b = &r.button;
    let checked = b.body(WidgetState::CHECKED);
    if checked.from_state.contains(PartStated::STROKE)
        && let Stroke::Uniform { width, .. } = checked.stroke.prevailing()
        && stroke_width_of(&b.body(WidgetState::NONE)) != Some(width)
    {
        return Err(Unmapped("button.body(CHECKED).stroke.width"));
    }
    let style = geometry::button_checked_from(
        state_text_color(
            &b.label(WidgetState::CHECKED),
            "button.label(CHECKED).color",
        )?,
        None,
        state_fill_of(&checked, "button.body(CHECKED).fill")?,
        None,
    );
    Ok(
        match state_stroke_color(&checked, "button.body(CHECKED).stroke.color") {
            Some(pen) => style.border_color(pen),
            None => style,
        },
    )
}

/// [`super::geometry::default_button_rest`].
pub(crate) fn default_button_rest(r: &ResolvedTheme) -> Mapped<Option<StyleRefinement>> {
    let b = &r.button;
    let default = b.body(WidgetState::DEFAULT);
    Ok(geometry::default_button_rest_from(
        state_fill_of(&default, "button.body(DEFAULT).fill")?,
        state_stroke_color(&default, "button.body(DEFAULT).stroke.color"),
        line_of(&b.body(WidgetState::NONE), "button.body(NONE).stroke.color")
            .map(|(_, color)| color),
    ))
}

/// [`super::geometry::checkbox`].
pub(crate) fn checkbox(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let label = r.checkbox.label(WidgetState::NONE);
    Ok(geometry::text(
        geometry::label_gap(r.checkbox.label_gap),
        &uncoloured_font(&label, "checkbox.label(NONE)")?,
        line_height(r),
    ))
}

/// [`super::geometry::radio`]: the 0.7.2 builder reads `checkbox.*`, which
/// serves the checkbox and the radio, so this reads the checkbox's homes too.
pub(crate) fn radio(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let label = r.checkbox.label(WidgetState::NONE);
    Ok(geometry::coloured_text(
        geometry::label_gap(r.checkbox.label_gap),
        &font(&label, "checkbox.label(NONE)")?,
        line_height(r),
    ))
}

/// [`super::geometry::list`].
pub(crate) fn list(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let container = r.list.container(WidgetState::NONE);
    Ok(geometry::list_from(
        line_of(&container, "list.container(NONE).stroke.color"),
        if container.stated.contains(PartStated::CORNERS) {
            Some(radius(&container, "list.container(NONE).corners")?)
        } else {
            None
        },
        fill(&container, "list.container(NONE).fill")?,
    ))
}

/// [`super::geometry::table`].
pub(crate) fn table(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let label = r.list.item_label(WidgetState::NONE);
    Ok(geometry::text(
        StyleRefinement::default(),
        &uncoloured_font(&label, "list.item_label(NONE)")?,
        line_height(r),
    ))
}

/// [`super::geometry::list_item`]: `list.row_height` at the row's height,
/// `list.row(NONE)`'s stated padding round the content, `list.item_font` at
/// the item label. The highlight's margin is the highlight's inset from the
/// row's rectangle (0.8.0 spec §5, L4), not the content's: kde-breeze's row
/// padding holds that margin already.
pub(crate) fn list_item(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let l = &r.list;
    let row = l.row(WidgetState::NONE);
    Ok(geometry::list_item_from(
        row.min_size[1],
        padding_of(&row),
        &font(&l.item_label(WidgetState::NONE), "list.item_label(NONE)")?,
        line_height(r),
        r.context.text_scale,
    ))
}

/// [`super::geometry::list_item_selected`].
pub(crate) fn list_item_selected(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    Ok(geometry::list_item_selected_from(text_color(
        &r.list.item_label(WidgetState::SELECTED),
        "list.item_label(SELECTED).color",
    )?))
}

/// [`super::geometry::data_table_size`].
pub(crate) fn data_table_size(r: &ResolvedTheme) -> Mapped<Size> {
    let l = &r.list;
    let label = l.item_label(WidgetState::NONE);
    Ok(geometry::data_table_size_from(
        l.row(WidgetState::NONE).min_size[1],
        text_size(&label, "list.item_label(NONE).size_px")?,
        stated_line(&label),
        line_height(r),
        r.context.text_scale,
    ))
}

/// [`super::geometry::list_header_height`].
pub(crate) fn list_header_height(r: &ResolvedTheme) -> Mapped<Option<Pixels>> {
    let l = &r.list;
    let label = l.item_label(WidgetState::NONE);
    Ok(geometry::list_header_height_from(
        l.header(WidgetState::NONE).min_size[1],
        text_size(&label, "list.item_label(NONE).size_px")?,
        stated_line(&label),
        line_height(r),
        r.context.text_scale,
    ))
}

/// [`super::geometry::tooltip`]. The panel's shadow is its stated layers
/// ([`shadows_of`]), none where it states that there is none, and
/// upstream's own `shadow_md` in `colors.shadow` where it states nothing
/// (`tooltip.border.shadow_enabled`'s home is the `SHADOWS` bit).
pub(crate) fn tooltip(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let t = &r.tooltip;
    let panel = &t.panel;
    let frame = geometry::tooltip_frame(&geometry::TooltipFrame {
        padding: padding_of(panel),
        radius: radius(panel, "tooltip.panel.corners")?,
        background: fill(panel, "tooltip.panel.fill")?,
        border: line_of(panel, "tooltip.panel.stroke.color"),
    });
    // A theme may state the font without its colour; the colour is the body's.
    let text = r.typography.over_body(Some(&t.text));
    Ok(geometry::with_shadows(
        geometry::coloured_text(frame, &font(&text, "tooltip.text")?, line_height(r)),
        shadows_of(panel),
        Some(hsla(r.colors.shadow)),
    ))
}

/// [`super::geometry::tooltip_content`].
pub(crate) fn tooltip_content(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let panel = &r.tooltip.panel;
    let [_, right, _, left] = padding_of(panel);
    Ok(geometry::tooltip_content_from(
        panel.max_size[0],
        [left, right],
        line_of(panel, "tooltip.panel.stroke.color").map(|(width, _)| width),
        text_size(&r.typography.body, "typography.body.size_px")?,
    ))
}

/// [`super::geometry::icon_size_small`].
pub(crate) fn icon_size_small(r: &ResolvedTheme) -> Mapped<Size> {
    Ok(geometry::icon_size(r.icons.sizes.small))
}

/// [`super::geometry::icon_size_large`].
pub(crate) fn icon_size_large(r: &ResolvedTheme) -> Mapped<Size> {
    Ok(geometry::icon_size(r.icons.sizes.large))
}

/// [`super::geometry::icon_size_dialog`].
pub(crate) fn icon_size_dialog(r: &ResolvedTheme) -> Mapped<Size> {
    Ok(geometry::icon_size(r.icons.sizes.dialog))
}

/// [`super::geometry::icon_size_panel`].
pub(crate) fn icon_size_panel(r: &ResolvedTheme) -> Mapped<Size> {
    Ok(geometry::icon_size(r.icons.sizes.panel))
}

/// [`super::geometry::scrollbar_gutter`].
pub(crate) fn scrollbar_gutter(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    Ok(geometry::scrollbar_gutter_from(
        r.scrollbar.overlay_mode,
        scrollbar_geometry(r)?.track_width,
    ))
}

/// [`super::geometry::input_group_button`]: `button.border.corner_radius`.
pub(crate) fn input_group_button(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    Ok(geometry::input_group_button_from(radius(
        &r.button.body(WidgetState::NONE),
        "button.body(NONE).corners",
    )?))
}

/// [`super::geometry::editor`]: `typography.monospace.line_height` where
/// stated, else `defaults.line_height`, alone.
pub(crate) fn editor(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    Ok(geometry::line_height_of(
        StyleRefinement::default(),
        stated_line(&r.typography.monospace),
        line_height(r),
    ))
}

/// [`super::geometry::widget_gap`].
pub(crate) fn widget_gap(r: &ResolvedTheme) -> Mapped<Option<Pixels>> {
    Ok(geometry::layout_metric(r.layout.widget_gap))
}

/// [`super::geometry::container_margin`].
pub(crate) fn container_margin(r: &ResolvedTheme) -> Mapped<Option<Pixels>> {
    Ok(geometry::layout_metric(r.layout.container_margin))
}

/// [`super::geometry::window_margin`].
pub(crate) fn window_margin(r: &ResolvedTheme) -> Mapped<Option<Pixels>> {
    Ok(geometry::layout_metric(r.layout.window_margin))
}

/// [`super::geometry::section_gap`].
pub(crate) fn section_gap(r: &ResolvedTheme) -> Mapped<Option<Pixels>> {
    Ok(geometry::layout_metric(r.layout.section_gap))
}

/// [`super::geometry::input`].
pub(crate) fn input(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let field = r.input.field(WidgetState::NONE);
    Ok(geometry::input_from(
        &geometry::FieldFrame {
            min_height: input_least_height(r),
            padding: padding_of(&field),
            radius: radius(&field, "input.field(NONE).corners")?,
            border_width: stroke_width_of(&field),
        },
        &font(&r.input.text(WidgetState::NONE), "input.text(NONE)")?,
        line_height(r),
        r.context.text_scale,
    ))
}

/// [`super::geometry::text_area`]: the multi-line field's frame, the
/// single-line field's font, as the 0.7.2 builder reads them, at the line
/// `text_area.text(NONE)` states: a single-line field states its font's
/// height, a multi-line one the text line (S §3.1); for a `Textarea` of
/// upstream's default `Size::Medium`.
pub(crate) fn text_area(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    text_area_of_size(r, Size::Medium)
}

/// [`super::geometry::text_area_xsmall`]: [`text_area`] for a `Textarea`
/// sized `Size::XSmall`.
pub(crate) fn text_area_xsmall(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    text_area_of_size(r, Size::XSmall)
}

/// [`text_area`] for a `Textarea` of `size`.
fn text_area_of_size(r: &ResolvedTheme, size: Size) -> Mapped<StyleRefinement> {
    let field = r.text_area.field(WidgetState::NONE);
    let text = r.input.text(WidgetState::NONE);
    let font = geometry::Font {
        line: stated_line(&r.text_area.text(WidgetState::NONE)),
        ..font(&text, "input.text(NONE)")?
    };
    Ok(geometry::text_area_from(
        &geometry::FieldFrame {
            min_height: None,
            padding: padding_of(&field),
            radius: radius(&field, "text_area.field(NONE).corners")?,
            border_width: stroke_width_of(&field),
        },
        &font,
        line_height(r),
        size,
    ))
}

/// [`super::geometry::input_height`].
pub(crate) fn input_height(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    Ok(geometry::input_height_from(
        input_least_height(r),
        stated_line(&r.input.text(WidgetState::NONE)),
        line_height(r),
        r.context.text_scale,
    ))
}

/// [`super::geometry::input_fill`]: `input.disabled_background`, a soft
/// option, where a rule states it for `DISABLED` (module doc of `next`), else
/// unset, so the fill at rest stands in as on the 0.7.2 path. A disabled
/// field fades by `input.disabled_opacity`, an opaque fill and the text on it
/// as one ([`faded_field`]), its line too ([`disabled_field_line`]); gpui-base
/// halves the text again (`input/base/element.rs`, `TextElement::prepaint`).
pub(crate) fn input_fill(r: &ResolvedTheme, disabled: bool) -> Mapped<StyleRefinement> {
    let i = &r.input;
    let field = geometry::FieldFill {
        rest: fill(&i.field(WidgetState::NONE), "input.field(NONE).fill")?,
        disabled_fill: state_fill_of(
            &i.field(WidgetState::DISABLED),
            "input.field(DISABLED).fill",
        )?,
        disabled_line: disabled_field_line(r),
        disabled_text: text_color(&i.text(WidgetState::DISABLED), "input.text(DISABLED).color")?,
        disabled_opacity: stated(i.disabled_opacity, "input.disabled_opacity")?,
    };
    Ok(geometry::field_fill(&faded_field(r, field), disabled))
}

/// The combo box trigger's frame, as [`super::geometry::select`] and `combobox` read it.
fn combo_frame(r: &ResolvedTheme) -> Mapped<geometry::ComboFrame> {
    let c = &r.combo_box;
    let field = c.field(WidgetState::NONE);
    Ok(geometry::ComboFrame {
        field: geometry::FieldFrame {
            min_height: least_height(&field, &c.label(WidgetState::NONE)),
            padding: padding_of(&field),
            radius: radius(&field, "combo_box.field(NONE).corners")?,
            border_width: stroke_width_of(&field),
        },
        arrow_area: c.arrow_area_width.is_some(),
        min_width: field.min_size[0],
        margin: combo_field_stated_margin(r)?,
    })
}

/// [`super::geometry::select`].
pub(crate) fn select(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    Ok(geometry::select_from(
        &combo_frame(r)?,
        &font(
            &r.combo_box.label(WidgetState::NONE),
            "combo_box.label(NONE)",
        )?,
        line_height(r),
        r.context.text_scale,
    ))
}

/// [`super::geometry::combobox`].
pub(crate) fn combobox(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    Ok(geometry::combobox_from(
        &combo_frame(r)?,
        &font(
            &r.combo_box.label(WidgetState::NONE),
            "combo_box.label(NONE)",
        )?,
        line_height(r),
        r.context.text_scale,
    ))
}

/// [`super::geometry::combo_box_fill`]: `combo_box.disabled_background` as
/// [`input_fill`] reads the input's, an opaque fill and the text on it
/// faded as one too; upstream's line stands, faded by that opacity alone.
pub(crate) fn combo_box_fill(r: &ResolvedTheme, disabled: bool) -> Mapped<StyleRefinement> {
    let c = &r.combo_box;
    let field = geometry::FieldFill {
        rest: fill(&c.field(WidgetState::NONE), "combo_box.field(NONE).fill")?,
        disabled_fill: state_fill_of(
            &c.field(WidgetState::DISABLED),
            "combo_box.field(DISABLED).fill",
        )?,
        disabled_line: None,
        disabled_text: text_color(
            &c.label(WidgetState::DISABLED),
            "combo_box.label(DISABLED).color",
        )?,
        disabled_opacity: stated(c.disabled_opacity, "combo_box.disabled_opacity")?,
    };

    Ok(geometry::field_fill(&faded_field(r, field), disabled))
}

/// [`super::geometry::menu_item`]: `menu.row_height` at the item's maximum
/// height, an exact height being stated as both, and `menu.min_row_height`
/// at its minimum, which the height rule takes only where no exact height is
/// stated, as 0.7.2's builder does.
pub(crate) fn menu_item(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let m = &r.menu;
    let item = m.item(WidgetState::NONE);
    Ok(geometry::menu_item_from(
        &geometry::MenuRow {
            row_height: item.max_size[1],
            min_row_height: item.min_size[1],
            padding: padding_of(&item),
            icon_text_gap: m.icon_text_gap,
        },
        &uncoloured_font(&m.item_label(WidgetState::NONE), "menu.item_label(NONE)")?,
        line_height(r),
        r.context.text_scale,
    ))
}

/// [`super::geometry::popover`].
pub(crate) fn popover(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let panel = &r.popover.panel;
    Ok(geometry::with_shadows(
        geometry::popover_from(
            padding_of(panel),
            radius(panel, "popover.panel.corners")?,
            line_of(panel, "popover.panel.stroke.color"),
        ),
        shadows_of(panel),
        None,
    ))
}

/// [`super::geometry::dialog`]: `dialog.panel` where stated, its edge on every side, and one
/// padding round the whole, that of content with neither header nor footer.
pub(crate) fn dialog(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let panel = &r.dialog.panel;
    let frame = geometry::DialogFrame {
        padding: r.dialog.content_padding(false, false),
        min_width: panel.min_size[0],
        min_height: panel.min_size[1],
        max_height: panel.max_size[1],
        radius: radius(panel, "dialog.panel.corners")?,
        background: fill(panel, "dialog.panel.fill")?,
        border: line_of(panel, "dialog.panel.stroke.color"),
    };
    let (built, shadows) = (geometry::dialog_from(&frame), shadows_of(panel));
    Ok(geometry::with_shadows(built, shadows, None))
}

/// 0 where `part`'s stroke is stated as none, which draws no line (spec
/// §10, rule 2): a builder that sets only the edge's colour sets its width
/// there too; `None` elsewhere, where it keeps upstream's.
fn no_line_width(part: &PartStyle) -> Option<f32> {
    (part.stated.contains(PartStated::STROKE) && matches!(part.stroke.prevailing(), Stroke::None))
        .then_some(0.0)
}

/// [`super::geometry::dialog_entrance`]: the two styles 0.7.2 has as its
/// builder maps them, and the two it lacks as the gpui-component entrances
/// that draw them (gpui-component 0.10.0 `src/dialog/entrance.rs:14-27`):
/// `Fade`, a fade in place, as `DialogEntrance::Fade`, and `None`, no
/// motion, as `DialogEntrance::None`.
pub(crate) fn dialog_entrance(r: &ResolvedTheme) -> Mapped<Option<DialogEntrance>> {
    let Some(style) = r.dialog.entrance else {
        return Ok(None);
    };
    match style {
        DialogEntranceStyle::ScaleFade
        | DialogEntranceStyle::FadeRise
        | DialogEntranceStyle::Fade => Ok(Some(DialogEntrance::Fade)),
        DialogEntranceStyle::None => Ok(Some(DialogEntrance::None)),
        _ => Err(Unmapped("dialog.entrance")),
    }
}

/// [`super::geometry::dialog_footer`].
pub(crate) fn dialog_footer(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    Ok(geometry::dialog_footer_from(r.dialog.button_gap))
}

/// [`super::geometry::dialog_title`].
pub(crate) fn dialog_title(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    Ok(geometry::coloured_text(
        StyleRefinement::default(),
        &font(&r.dialog.title, "dialog.title")?,
        line_height(r),
    ))
}

/// [`super::geometry::dialog_description`].
pub(crate) fn dialog_description(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    Ok(geometry::coloured_text(
        StyleRefinement::default(),
        &font(&r.dialog.body, "dialog.body")?,
        line_height(r),
    ))
}

/// [`super::geometry::dialog_max_width`]; `None` where the theme states no
/// maximum width (`dialog.panel.max_size[0]`), and the dialog keeps
/// gpui-component's own.
pub(crate) fn dialog_max_width(r: &ResolvedTheme) -> Mapped<Option<Pixels>> {
    Ok(r.dialog.panel.max_size[0].map(px))
}

/// [`super::geometry::status_bar`].
pub(crate) fn status_bar(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let s = &r.status_bar;
    Ok(geometry::status_bar_from(
        padding_of(&s.bar),
        bar_lines(&s.bar, "status_bar.bar.stroke")?,
        &font(&s.label, "status_bar.label")?,
        line_height(r),
    ))
}

/// [`super::geometry::title_bar`]: the bar's frame ([`title_bar_frame`],
/// flat under KWin's decoration, [`kwin_flat`]), its title in
/// `window.title(normal)`'s font and in its colour where the theme states
/// one ([`title_text`]): an unread scheme colour leaves gpui-component's.
pub(crate) fn title_bar(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    title_text(title_bar_frame(r)?, &r.window.title(normal_window()), r)
}

/// [`super::geometry::title_bar_inactive`]: the title bar's fill of
/// `inactive`, the theme resolved for an inactive window
/// (`ThemeContext::window_active` false, 0.8.0 spec §3), as upstream's
/// gradient over [`window_fill`] of `r`, the theme the connector installs,
/// or flat under KWin's decoration ([`kwin_flat`]); gpui-component's own
/// where `inactive` states none ([`components_title_bar`]); then
/// [`inactive_halves`]. Each is set outright, so 0.8.2's order, after
/// [`title_bar`] of `r`, draws the colours [`title_bar`] of `inactive` does.
pub(crate) fn title_bar_inactive(
    r: &ResolvedTheme,
    inactive: &ResolvedTheme,
) -> Mapped<StyleRefinement> {
    let bar_fill = fill_of(
        &inactive.window.title_bar(normal_window()),
        "window.title_bar(normal).fill, inactive",
    )?;
    let bar = match bar_fill {
        Some(bar_fill) if !kwin_decoration(inactive) => {
            geometry::title_bar_inactive_from(bar_fill, window_fill(r)?)
        }
        Some(_) => kwin_flat(inactive, StyleRefinement::default())?,
        None => components_title_bar(r)?,
    };
    inactive_halves(bar, r, inactive)
}

/// [`super::geometry::toolbar`]: the bar's frame, the toolbar button's label.
pub(crate) fn toolbar(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let t = &r.toolbar;
    let bar = t.bar(WidgetState::NONE);
    Ok(geometry::toolbar_from(
        &geometry::ToolbarFrame {
            bar_height: bar.min_size[1],
            item_gap: t.item_gap,
            padding: padding_of(&bar),
            background: fill(&bar, "toolbar.bar(NONE).fill")?,
            border: bar_lines(&bar, "toolbar.bar(NONE).stroke")?,
        },
        &font(
            &t.button_label(WidgetState::NONE),
            "toolbar.button_label(NONE)",
        )?,
        line_height(r),
    ))
}

/// A bar's lines as the theme states its stroke, every side it states and
/// none it does not, the connector cutting none (the datums decision
/// §11): one stroke's round the bar ([`line_of`]), else each side's of a
/// per-side stroke, its width, none (a width of 0) where it draws no line.
/// `None` where the theme states no stroke, and the bar keeps the widget's
/// own. `Unmapped` at `home` where the drawn sides differ in colour, which
/// gpui's border of one colour cannot draw, or a side is painted in
/// gradients alone.
fn bar_lines(bar: &PartStyle, home: &'static str) -> Mapped<Option<geometry::BarLines>> {
    if let Some((width, color)) = line_of(bar, home) {
        return Ok(Some(([width; 4], color)));
    }
    let Some(sides) = stroke_sides(bar, home)? else {
        return Ok(None);
    };
    let mut colors = sides.iter().flatten().map(|&(color, _)| color);
    let Some(color) = colors.next() else {
        return Ok(Some(([0.0; 4], Hsla::transparent_black())));
    };
    if colors.any(|other| other != color) {
        return Err(Unmapped(home));
    }
    let width = |side: Option<(Hsla, f32)>| match side {
        Some((_, width)) => width,
        None => 0.0,
    };
    Ok(Some((sides.map(width), color)))
}

/// [`super::geometry::icon_size_toolbar`].
pub(crate) fn icon_size_toolbar(r: &ResolvedTheme) -> Mapped<Size> {
    let icon = r.toolbar.button_icon(WidgetState::NONE);
    Ok(geometry::icon_size(
        icon.stated.contains(IconStated::SIZE).then_some(icon.size),
    ))
}

/// [`super::geometry::toolbar_button_rest`]: `toolbar.button_hover_border_color` at the hovered
/// toolbar button's stroke, a soft option, where a rule states it for the state (module doc of
/// `next`); the push button's stroke and padding; `toolbar.button(NONE).min_size`;
/// [`super::tool_margin`]; in [`toolbar_capsule`].
pub(crate) fn toolbar_button_rest(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let body = r.button.body(WidgetState::NONE);
    let style = match stroke_width_of(&body) {
        Some(width) => geometry::toolbar_button_rest_from(
            state_stroke_color(
                &r.toolbar.button(WidgetState::HOVER),
                "toolbar.button(HOVER).stroke.color",
            )
            .is_some(),
            width,
            padding_of(&body),
        ),
        None => StyleRefinement::default(),
    };
    let least = r.toolbar.button(WidgetState::NONE).min_size;
    let style = geometry::stated_least_size(style, least);
    toolbar_capsule(r, geometry::stated_margin(style, super::tool_margin(r)?))
}

/// [`super::geometry::toolbar_button_checked`]: each soft option where a rule
/// states it for its state (module doc of `next`), else unset; an unstated
/// checked fill is gpui-component's own selected ghost's, `secondary_active`
/// (gpui-component 0.10.0 `button/button.rs:1346`), from [`super::apply`], and
/// the label `toolbar.button_label(CHECKED)`'s, else `button.label(CHECKED)`'s,
/// else the variant's own: never another state's (0.8.0 spec §10, rule 0a).
pub(crate) fn toolbar_button_checked(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let checked = r.toolbar.button(WidgetState::CHECKED);
    let (_, own_selected) = flat_button_states(r)?;
    let checked_text_color = match state_text_color(
        &r.toolbar.button_label(WidgetState::CHECKED),
        "toolbar.button_label(CHECKED).color",
    )? {
        Some(color) => Some(color),
        None => state_text_color(
            &r.button.label(WidgetState::CHECKED),
            "button.label(CHECKED).color",
        )?,
    };
    Ok(geometry::toolbar_button_checked_from(
        &geometry::ToolbarChecked {
            button_checked_background: state_fill_of(&checked, "toolbar.button(CHECKED).fill")?,
            button_active_background: None,
            button_checked_border_color: state_stroke_color(
                &checked,
                "toolbar.button(CHECKED).stroke.color",
            ),
            checked_text_color,
            active_text_color: None,
            active_background: Some(own_selected),
        },
    ))
}

/// The toolbar button states, what [`super::variants::toolbar_button`]
/// gives its variant: the toolbar
/// button's hovered fill, stroke and label and pressed fill, soft options, each
/// where a rule states it for its state (module doc of `next`), else `None`.
pub(crate) fn toolbar_button_states(r: &ResolvedTheme) -> Mapped<ToolbarButtonStates> {
    let t = &r.toolbar;
    let hovered = t.button(WidgetState::HOVER);
    Ok(ToolbarButtonStates {
        hover: state_fill_of(&hovered, "toolbar.button(HOVER).fill")?,
        hover_border: state_stroke_color(&hovered, "toolbar.button(HOVER).stroke.color"),
        active: state_fill_of(
            &t.button(WidgetState::PRESSED),
            "toolbar.button(PRESSED).fill",
        )?,
        hover_foreground: state_text_color(
            &t.button_label(WidgetState::HOVER),
            "toolbar.button_label(HOVER).color",
        )?,
    })
}

/// [`super::geometry::progress`]: `progress_bar.track_height` at the track's
/// minimum height, an exact height being stated as its minimum and maximum;
/// a size the theme leaves unstated is the bar's own.
pub(crate) fn progress(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let track = r.progress_bar.track(WidgetState::NONE);
    Ok(geometry::progress_from(
        track.min_size[1],
        radius(&track, "progress_bar.track(NONE).corners")?,
        track.min_size[0],
    ))
}

/// [`super::geometry::group_box_content`]. A card whose stroke or corners
/// the theme leaves unstated gets no border or no radius from the
/// refinement, and the group box keeps gpui-component's own.
pub(crate) fn group_box_content(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let container = r.card.container(WidgetState::NONE);
    let rounded = container.stated.contains(PartStated::CORNERS);
    let line = line_of(&container, "card.container(NONE).stroke.color");
    Ok(geometry::with_shadows(
        geometry::group_box_content_from(&geometry::CardFrame {
            padding: padding_of(&container),
            radius: rounded
                .then(|| radius(&container, "card.container(NONE).corners"))
                .transpose()?,
            border_width: line.map(|(width, _)| width),
            border_color: line.map(|(_, color)| color),
            background: fill(&container, "card.container(NONE).fill")?,
        }),
        shadows_of(&container),
        None,
    ))
}

/// [`super::geometry::accordion_title`].
pub(crate) fn accordion_title(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let e = &r.expander;
    let header = e.header(WidgetState::NONE);
    Ok(geometry::accordion_title_from(
        stated(header.min_size[1], "expander.header(NONE).min_size[1]")?,
        crate::padding_of(&header),
        text_color(
            &e.header_label(WidgetState::NONE),
            "expander.header_label(NONE).color",
        )?,
    ))
}

/// [`super::geometry::accordion`]: the edge's colour, and its width only
/// where the stroke is stated as none, 0 (0.8.0 spec §10, rule 2). A stated
/// visible width is not set: the one refinement lands on the `Accordion`,
/// edged on every side, and on each `AccordionItem`, edged at the bottom
/// but the last (gpui-component 0.10.0 `src/accordion.rs:108-114`,
/// `:380-384`), so a width on every side would frame each item, and upstream's
/// `border_1` and `border_b_1` stand.
pub(crate) fn accordion(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let container = r.expander.container(WidgetState::NONE);
    let unframed = (r.expander.frame_enabled == Some(false)).then_some(0.0);
    Ok(geometry::accordion_from(
        line_of(&container, "expander.container(NONE).stroke.color").map(|(_, color)| color),
        unframed.or_else(|| no_line_width(&container)),
    ))
}

/// [`super::geometry::accordion_hover`]: `expander.hover_background`, a soft
/// option, where a rule states it for `HOVER` (module doc of `next`), else
/// unset.
pub(crate) fn accordion_hover(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    Ok(geometry::accordion_hover_from(state_fill_of(
        &r.expander.header(WidgetState::HOVER),
        "expander.header(HOVER).fill",
    )?))
}

/// [`super::geometry::accordion_content`].
pub(crate) fn accordion_content(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let content = r.expander.content(WidgetState::NONE);
    Ok(geometry::accordion_content_from(
        crate::fill_of(&content, "expander.content(NONE).fill")?,
        crate::padding_of(&content),
    ))
}

/// [`super::geometry::spinner_size`].
pub(crate) fn spinner_size(r: &ResolvedTheme) -> Mapped<Size> {
    Ok(geometry::spinner_size_from(r.spinner.diameter))
}

/// [`super::geometry::link`]: `link.underline_enabled` at the label's
/// decoration, an underline or none, stated.
pub(crate) fn link(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let l = &r.link;
    let label = l.label(WidgetState::NONE);
    if !label.stated.contains(TextStated::DECORATION) {
        return Err(Unmapped("link.label(NONE).decoration"));
    }
    let underlined = match label.decoration.kind {
        DecorationKind::Underline => true,
        DecorationKind::None => false,
        _ => return Err(Unmapped("link.label(NONE).decoration")),
    };
    Ok(geometry::link_from(
        &uncoloured_font(&label, "link.label(NONE)")?,
        line_height(r),
        fill_of(&l.container(WidgetState::NONE), "link.container(NONE).fill")?,
        underlined,
    ))
}

/// [`super::variants::switch_color`].
pub(crate) fn switch_color(r: &ResolvedTheme) -> Mapped<Hsla> {
    fill(
        &r.switch.track(WidgetState::CHECKED),
        "switch.track(CHECKED).fill",
    )
}

/// The colour of [`super::variants::bordered_button`]'s variant: the
/// hovered body's stroke colour, `button.body(HOVER).stroke.color`, where a
/// rule states it for the state (module doc of `next`), else `None`, where
/// there is no such variant (`crate::toolkit::variants::bordered_button_from`
/// returns none).
pub(crate) fn hover_border(r: &ResolvedTheme) -> Mapped<Option<Hsla>> {
    Ok(state_stroke_color(
        &r.button.body(WidgetState::HOVER),
        "button.body(HOVER).stroke.color",
    ))
}

/// The hovered label of [`super::variants::bordered_button`]'s variant:
/// `button.label(HOVER).color`, a soft option, where a rule states it for
/// the state (module doc of `next`), else `None`, and the label keeps the
/// variant's foreground under the pointer.
pub(crate) fn hover_label(r: &ResolvedTheme) -> Mapped<Option<Hsla>> {
    state_text_color(
        &r.button.label(WidgetState::HOVER),
        "button.label(HOVER).color",
    )
}

/// The default button's frame hovered and pressed: the hovered body's stroke
/// where a rule states it for the state (`button.hover_border_color`), else
/// the default body's stroke (`button.default_button_border_color`, else
/// `button.border.color`, 0.7.2's fallback); `None` where neither is one
/// line gpui's border of one colour draws, and the variant takes its own
/// colour, the theme's `transparent` (gpui-component 1.2.0
/// `src/button/button.rs`, `ButtonCustomVariant::new`), which is
/// `Hsla::transparent_black()` (`src/theme/mod.rs:843`).
fn default_hover_frame(hovered: &PartStyle, default: &PartStyle) -> Option<Hsla> {
    state_stroke_color(hovered, "button.body(HOVER).stroke.color")
        .or_else(|| line_of(default, "button.body(DEFAULT).stroke.color").map(|(_, color)| color))
}

/// The states [`super::variants::default_button`] gives its variant
/// (`crate::toolkit::variants::default_button_from`):
/// `button.default_button_background` at the default body's fill,
/// `button.default_button_text_color` at the default label's colour (a theme
/// with no rule for the state returns `button.font.color`, 0.7.2's fallback)
/// and the frame [`default_hover_frame`] gives. `DEFAULT` is a state, so
/// `button.default_button_background` is unset, and the states `None` as in
/// 0.7.2, where no rule states the default body's fill (its `from_state` bit).
///
/// The default button's own hovered label, `button.label(DEFAULT|HOVER).color`,
/// a soft option, is asked for both states (0.8.0 spec §2, `from_state`):
/// `Some` where a rule that requires both has written it. A rule for
/// `DEFAULT` alone is the rest label above, and one for `HOVER` alone the
/// plain hovered button's, which belongs to that button's hovered fill: the
/// variant keeps the default fill under the pointer. A rule for `HOVER`
/// alone that comes after one for both still writes the colour and keeps the
/// mark (`StateMark::Keep`, later rules win), so the label is then that
/// rule's, as the theme resolves the hovered default button; no bundled
/// preset has a label rule for `DEFAULT|HOVER`.
pub(crate) fn default_button_states(r: &ResolvedTheme) -> Mapped<Option<DefaultButtonStates>> {
    let b = &r.button;
    let default = b.body(WidgetState::DEFAULT);
    let Some(hover) = state_fill_of(&default, "button.body(DEFAULT).fill")? else {
        return Ok(None);
    };
    let both = WidgetState::DEFAULT | WidgetState::HOVER;
    Ok(Some(DefaultButtonStates {
        hover,
        foreground: text_color(
            &b.label(WidgetState::DEFAULT),
            "button.label(DEFAULT).color",
        )?,
        hover_frame: default_hover_frame(&b.body(WidgetState::HOVER), &default)
            .unwrap_or(Hsla::transparent_black()),
        hover_foreground: state_text_color(
            &b.label(ButtonQuery::new(both).asking(both)),
            "button.label(DEFAULT|HOVER).color",
        )?,
    }))
}

/// The flat button's hovered outline, the edge of
/// [`super::variants::ghost_button`]'s variant:
/// `button.body(HOVER; variant=Flat).stroke.color`, a soft option, where a
/// rule states it for the state (module doc of `next`), else `None`. A rule
/// that names no variant is the flat button's too (0.8.0 spec §1, "Axis values
/// without data"), so a theme that states no flat rule gives it the push
/// button's hovered stroke.
pub(crate) fn ghost_hover_border(r: &ResolvedTheme) -> Mapped<Option<Hsla>> {
    Ok(state_stroke_color(
        &r.button.body(ButtonQuery::flat().state(WidgetState::HOVER)),
        "button.body(HOVER; variant=Flat).stroke.color",
    ))
}

/// The flat button's hovered label, that of
/// [`super::variants::ghost_button`]'s variant:
/// `button.label(HOVER; variant=Flat).color`, a soft option, where a rule
/// states it for the state (module doc of `next`), else `None`, and the
/// label keeps the variant's foreground under the pointer. A rule that names
/// no variant is the flat button's too, as for [`ghost_hover_border`].
pub(crate) fn ghost_hover_label(r: &ResolvedTheme) -> Mapped<Option<Hsla>> {
    state_text_color(
        &r.button
            .label(ButtonQuery::flat().state(WidgetState::HOVER)),
        "button.label(HOVER; variant=Flat).color",
    )
}

/// [`super::geometry::ghost_button_rest`]: where [`ghost_hover_border`]
/// states the outline, a transparent fill and a transparent border of the
/// hovered flat body's stroke width, each stated side of the push button's
/// padding, which [`button`] gives the Button, less that width
/// ([`geometry::toolbar_button_rest_from`]); nothing where it states none.
pub(crate) fn ghost_button_rest(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    ghost_rest_within(r, padding_of(&r.button.body(WidgetState::NONE)))
}

/// The builder of [`super::geometry::ghost_button_rest_own_padding`]: where
/// [`ghost_hover_border`] states the outline, a transparent fill and a
/// transparent border of the hovered flat body's stroke width, and no
/// padding side, so the Button's own stands; nothing where it states none.
pub(crate) fn ghost_button_rest_own_padding(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    ghost_rest_within(r, [None; 4])
}

/// The rest of [`ghost_button_rest`] and [`ghost_button_rest_own_padding`],
/// the padding sides `padding` less the hovered flat body's stroke width
/// ([`geometry::toolbar_button_rest_from`]).
fn ghost_rest_within(r: &ResolvedTheme, padding: [Option<f32>; 4]) -> Mapped<StyleRefinement> {
    if ghost_hover_border(r)?.is_none() {
        return Ok(StyleRefinement::default());
    }
    let hovered = r.button.body(ButtonQuery::flat().state(WidgetState::HOVER));
    Ok(match stroke_width_of(&hovered) {
        Some(width) => geometry::toolbar_button_rest_from(true, width, padding),
        None => StyleRefinement::default(),
    })
}

/// [`super::geometry::ghost_button_checked`]: where a rule states the
/// checked flat body's stroke for `CHECKED`,
/// `button.body(CHECKED; variant=Flat).stroke`, a border of its width in its
/// colour, each stated side of the push button's padding less that width
/// ([`geometry::toolbar_button_rest_from`]), and no fill, so the selected
/// style's stands; nothing where none does.
pub(crate) fn ghost_button_checked(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let checked = r
        .button
        .body(ButtonQuery::flat().state(WidgetState::CHECKED));
    let (Some(color), Some(width)) = (
        state_stroke_color(&checked, "button.body(CHECKED; variant=Flat).stroke.color"),
        stroke_width_of(&checked),
    ) else {
        return Ok(StyleRefinement::default());
    };
    let mut style = geometry::toolbar_button_rest_from(
        true,
        width,
        padding_of(&r.button.body(WidgetState::NONE)),
    );
    style.background = None;
    Ok(style.border_color(color))
}

/// `style`, [`toolbar_button_rest`]'s, laid in the toolbar button's own fill
/// and corners at rest, `toolbar.button(NONE)`'s, each where stated (spec
/// §10, rule 0), the fill over the outline's transparent one. Upstream
/// replays the refinement over the selected and disabled styles
/// (gpui-component 0.10.0 `button/button.rs:834-850`), and its hover and
/// press styles lie over it.
fn toolbar_capsule(r: &ResolvedTheme, style: StyleRefinement) -> Mapped<StyleRefinement> {
    let rest = r.toolbar.button(WidgetState::NONE);
    let style = match fill_of(&rest, "toolbar.button(NONE).fill")? {
        Some(fill) => style.bg(fill),
        None => style,
    };
    Ok(if rest.stated.contains(PartStated::CORNERS) {
        style.rounded(px(radius(&rest, "toolbar.button(NONE).corners")?.max(0.0)))
    } else {
        style
    })
}

/// The disabled state of a toolbar `Button` built on
/// [`super::variants::toolbar_button`], applied after
/// [`toolbar_button_rest`]: `toolbar.button(DISABLED)`'s fill and corners,
/// each where a rule states it for `DISABLED` (module doc of `next`), else
/// unset, so the rest refinement upstream replays over the disabled style
/// (gpui-component 0.10.0 `button/button.rs:843-850`) stands, the theme's
/// value at rest (0.8.0 spec §10, rule 0); and the text colour
/// `toolbar.button_label(DISABLED).color` where a rule states it for
/// `DISABLED`, else unset, and the disabled style's own text colour stands
/// (gpui-component 0.10.0 `button/button.rs:1374-1385`,
/// `ButtonVariant::disabled`). An untinted `Icon` takes the Button's text
/// colour (gpui-component 0.10.0 `src/icon.rs`, `into_svg`), so it follows
/// the label. A disabled Button only: upstream replays the refinement at
/// rest too.
pub(crate) fn toolbar_button_disabled(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let disabled = r.toolbar.button(WidgetState::DISABLED);
    let style = match state_fill_of(&disabled, "toolbar.button(DISABLED).fill")? {
        Some(fill) => StyleRefinement::default().bg(fill),
        None => StyleRefinement::default(),
    };
    let style = match state_text_color(
        &r.toolbar.button_label(WidgetState::DISABLED),
        "toolbar.button_label(DISABLED).color",
    )? {
        Some(color) => style.text_color(color),
        None => style,
    };
    Ok(if disabled.from_state.contains(PartStated::CORNERS) {
        style.rounded(px(
            radius(&disabled, "toolbar.button(DISABLED).corners")?.max(0.0)
        ))
    } else {
        style
    })
}

/// The colour a toolbar Button's icon is tinted in, in `state`:
/// `toolbar.button_icon(NONE).color` at rest where stated; in another state
/// `toolbar.button_icon(state).color` where a rule states it for the state
/// (module doc of `next`); else `None`, and the icon keeps the colour it is
/// drawn in: an untinted `Icon` takes the Button's text colour
/// (gpui-component 0.10.0 `src/icon.rs`, `into_svg`), so a checked Button's
/// icon follows its checked label, the toolkit's own treatment (0.8.0 spec §10,
/// rule 0), and under the pointer the hovered label where the variant has
/// one ([`super::variants::toolbar_button`]). An `Icon` takes one
/// colour (gpui-component 0.10.0 `src/icon.rs`, `Styled for Icon`), so the
/// tint of the state a Button is built in stays under the pointer and
/// pressed.
pub(crate) fn toolbar_button_icon_color(r: &ResolvedTheme, state: WidgetState) -> Option<Hsla> {
    icon_color_in(&r.toolbar.button_icon(state), state)
}

/// [`toolbar_button_icon_color`] of a flat Button built on
/// [`super::variants::ghost_button`]: `button.icon(NONE; variant=Flat).color`
/// at rest where stated; in another state
/// `button.icon(state; variant=Flat).color` where a rule states it for the
/// state; else `None`, and the icon keeps the Button's text colour, which
/// under the pointer is the hovered label where the variant has one
/// ([`super::variants::ghost_button`]).
pub(crate) fn ghost_button_icon_color(r: &ResolvedTheme, state: WidgetState) -> Option<Hsla> {
    icon_color_in(&r.button.icon(ButtonQuery::flat().state(state)), state)
}

/// The colour of `icon`, queried in `state`, as
/// [`toolbar_button_icon_color`] takes it: stated at rest, else stated by a
/// rule for the state.
fn icon_color_in(icon: &IconStyle, state: WidgetState) -> Option<Hsla> {
    let bits = if state == WidgetState::NONE {
        icon.stated
    } else {
        icon.from_state
    };
    bits.contains(IconStated::COLOR).then(|| icon_color(icon))
}

/// [`super::geometry::inline_code`].
pub(crate) fn inline_code(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let code = &r.rich_text.code;
    let mut style = match fill_of(code, "rich_text.code.fill")? {
        Some(fill) => StyleRefinement::default().bg(fill),
        None => StyleRefinement::default().bg(theme_color(r)?.muted),
    };
    style = geometry::bordered(style, line_of(code, "rich_text.code.stroke.color"));
    if let Some(width) = no_line_width(code) {
        style = style.border(px(width));
    }
    if let Some(radius) = radius_of(code) {
        style = style.rounded(px(radius));
    }
    let [top, right, bottom, left] = padding_of(code);
    if let Some(top) = top {
        style = style.pt(px(top));
    }
    if let Some(right) = right {
        style = style.pr(px(right));
    }
    if let Some(bottom) = bottom {
        style = style.pb(px(bottom));
    }
    if let Some(left) = left {
        style = style.pl(px(left));
    }
    let colour = text_color_of(&r.rich_text.code_label);
    Ok(text_refined(style, &r.rich_text.code_label, colour))
}

/// [`super::geometry::blockquote`].
pub(crate) fn blockquote(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let quote = &r.rich_text.quote;
    let mut style = StyleRefinement::default();
    if let Some(fill) = fill_of(quote, "rich_text.quote.fill")? {
        style = style.bg(fill);
    }
    style = geometry::bordered(style, line_of(quote, "rich_text.quote.stroke.color"));
    if let Some(width) = no_line_width(quote) {
        style = style.border(px(width));
    }
    let [top, right, bottom, left] = padding_of(quote);
    if let Some(top) = top {
        style = style.pt(px(top));
    }
    if let Some(right) = right {
        style = style.pr(px(right));
    }
    if let Some(bottom) = bottom {
        style = style.pb(px(bottom));
    }
    if let Some(left) = left {
        style = style.pl(px(left));
    }
    let [top, right, bottom, left] = super::stated_margin_of(
        quote,
        [
            "rich_text.quote.margin.top",
            "rich_text.quote.margin.right",
            "rich_text.quote.margin.bottom",
            "rich_text.quote.margin.left",
        ],
    )?;
    if let Some(top) = top {
        style = style.mt(px(top));
    }
    if let Some(bottom) = bottom {
        style = style.mb(px(bottom));
    }
    if right.is_some() || left.is_some() {
        style = style.w_auto();
    }
    if let Some(right) = right {
        style = style.mr(px(right));
    }
    if let Some(left) = left {
        style = style.ml(px(left));
    }
    let colour = text_color(&r.rich_text.quote_label, "rich_text.quote_label.color").ok();
    Ok(text_refined(style, &r.rich_text.quote_label, colour))
}

/// [`super::geometry::list_marker`].
pub(crate) fn list_marker(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let rich = &r.rich_text;
    let bullet = fill_of(&rich.bullet, "rich_text.bullet.fill")?;
    let number = text_color_of(&rich.number);
    let mut style = match bullet.zip(number) {
        Some((bullet, number)) if bullet == number => StyleRefinement::default().text_color(bullet),
        _ => StyleRefinement::default(),
    };
    if rich.block_spacing.is_none() {
        return Ok(style);
    }
    if let Some(indent) = stated_length(rich.list_indent, "rich_text.list_indent")? {
        style = style.min_w(px(indent));
    }
    if let Some(gap) = stated_length(rich.bullet_gap, "rich_text.bullet_gap")? {
        style = style.pr(px(gap));
    }
    Ok(style)
}

/// [`super::geometry::paragraph_gap`].
pub(crate) fn paragraph_gap(r: &ResolvedTheme) -> Mapped<Option<Pixels>> {
    Ok(stated_length(r.rich_text.block_spacing, "rich_text.block_spacing")?.map(px))
}

/// `length`, where stated, as a refinement takes it.
///
/// # Errors
///
/// [`Unmapped`] at `home` where the theme states a length that is not
/// finite or is below 0.
fn stated_length(length: Option<f32>, home: &'static str) -> Mapped<Option<f32>> {
    match length {
        Some(length) if !(length.is_finite() && length >= 0.0) => Err(Unmapped(home)),
        length => Ok(length),
    }
}

/// `style` with `colour`, `label`'s where stated, and what `label`, a
/// document's text, states of its family, its size, its weight and its
/// slant, each where stated, as `TextView`'s inline code and block quote
/// styles take them (gpui-base `text/style.rs`, `with_inline_code_style`,
/// `with_blockquote_style`).
fn text_refined(
    mut style: StyleRefinement,
    label: &TextStyle,
    colour: Option<Hsla>,
) -> StyleRefinement {
    let stated = label.stated;
    if let Some(colour) = colour {
        style = style.text_color(colour);
    }
    if stated.contains(TextStated::FAMILY) {
        style = style.font_family(crate::font_family(&label.family));
    }
    if stated.contains(TextStated::SIZE_PX) {
        style = style.text_size(px(label.size_px));
    }
    if stated.contains(TextStated::WEIGHT) {
        style = style.font_weight(gpui::FontWeight(f32::from(label.weight)));
    }
    if let Some(slant) =
        super::font_style(label.style).filter(|_| stated.contains(TextStated::STYLE))
    {
        style.text_style().font_style = Some(slant);
    }
    style
}

/// [`super::geometry::input_token`].
pub(crate) fn input_token(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let chip = r.tag.container(WidgetState::NONE);
    let mut style = StyleRefinement::default();
    if let Some(fill) = fill_of(&chip, "tag.container(NONE).fill")? {
        style = style.bg(fill);
    }
    style = geometry::bordered(style, line_of(&chip, "tag.container(NONE).stroke.color"));
    if let Some(width) = no_line_width(&chip) {
        style = style.border(px(width));
    }
    if let Some(radius) = radius_of(&chip) {
        style = style.rounded(px(radius));
    }
    if let Some(color) = text_color_of(&r.tag.label(WidgetState::NONE)) {
        style = style.text_color(color);
    }
    Ok(style)
}

/// [`super::geometry::input_token_selected`].
pub(crate) fn input_token_selected(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let text = hsla(r.colors.text_selection.foreground);
    Ok(StyleRefinement::default().text_color(text))
}

/// [`super::geometry::dialog_placement`]: `Some(true)` for
/// `DialogPlacement::Centered`, `None` where the theme states no place.
pub(crate) fn dialog_placement(r: &ResolvedTheme) -> Mapped<Option<bool>> {
    match r.dialog.placement {
        None => Ok(None),
        Some(DialogPlacement::Centered) => Ok(Some(true)),
        Some(_) => Err(Unmapped("dialog.placement")),
    }
}

/// `style` with what `part` states of a box gpui-component draws: its fill,
/// its line where [`line_of`] gives one, its corners and its shadows; the
/// rest stays the widget's own.
fn boxed(
    style: StyleRefinement,
    part: &PartStyle,
    fill: &'static str,
    line: &'static str,
) -> Mapped<StyleRefinement> {
    let style = match fill_of(part, fill)? {
        Some(fill) => style.bg(fill),
        None => style,
    };
    let style = geometry::bordered(style, line_of(part, line));
    let style = match radius_of(part) {
        Some(radius) => style.rounded(px(radius)),
        None => style,
    };
    Ok(geometry::with_shadows(style, shadows_of(part), None))
}

/// `style` lettered as `text`, its font, line and colour, where it states
/// anything.
fn lettered(
    r: &ResolvedTheme,
    style: StyleRefinement,
    text: &native_theme::TextStyle,
    home: &'static str,
) -> Mapped<StyleRefinement> {
    if text.stated.is_empty() {
        return Ok(style);
    }
    Ok(geometry::coloured_text(
        style,
        &font(text, home)?,
        line_height(r),
    ))
}

/// [`super::geometry::group_box`].
pub(crate) fn group_box(r: &ResolvedTheme) -> Mapped<super::geometry::GroupBoxStyles> {
    let g = &r.group_box;
    group_box_of(
        r,
        &g.container(WidgetState::NONE),
        &g.title(WidgetState::NONE),
        [
            "group_box.container(NONE).fill",
            "group_box.container(NONE).stroke.color",
            "group_box.title(NONE)",
        ],
    )
}

/// [`super::geometry::group_box`] of the frame `container` and the title
/// `title`, `homes` the frame's fill's, its line's and the title's, which is
/// lettered in what the theme states of it.
pub(crate) fn group_box_of(
    r: &ResolvedTheme,
    container: &PartStyle,
    title: &TextStyle,
    homes: [&'static str; 3],
) -> Mapped<super::geometry::GroupBoxStyles> {
    use super::geometry::GroupBoxStyles;
    use native_theme::{Direction, TitleAlign, TitlePlacement};
    let g = &r.group_box;
    let [fill, line, letters] = homes;
    let padding = padding_of(container);
    let root = boxed(StyleRefinement::default(), container, fill, line)?;
    // A title whose font was not read (macOS', measured/macos-rows.md
    // MAC-60.23: its colour alone) keeps gpui-component's in what the theme
    // leaves unstated.
    let whole = TextStated::FAMILY
        | TextStated::SIZE_PX
        | TextStated::WEIGHT
        | TextStated::STYLE
        | TextStated::COLOR;
    let lettering = if title.stated.contains(whole) {
        lettered(r, StyleRefinement::default(), title, letters)?
    } else {
        text_refined(StyleRefinement::default(), title, text_color_of(title))
    };
    let rtl = r.context.direction == Direction::Rtl;
    let lettering = match g.title_align {
        None => lettering,
        Some(TitleAlign::Center) => lettering.text_center(),
        Some(TitleAlign::Start) if rtl => lettering.text_right(),
        Some(TitleAlign::Start) => lettering.text_left(),
        Some(TitleAlign::End) if rtl => lettering.text_left(),
        Some(TitleAlign::End) => lettering.text_right(),
        Some(_) => return Err(Unmapped("group_box.title_align")),
    };
    let content_untitled = geometry::padding(StyleRefinement::default(), padding);
    match g.title_placement {
        None | Some(TitlePlacement::Inside) => {}
        // The frame is the content's, and begins under the title.
        Some(TitlePlacement::Above) => {
            let content = geometry::padding(root, padding);
            return Ok(GroupBoxStyles {
                root: StyleRefinement::default().gap(px(0.0)),
                title: match g.title_padding {
                    Some(around) => lettering
                        .mr(px(around.right))
                        .mb(px(around.bottom))
                        .ml(px(around.left)),
                    None => lettering,
                },
                content_untitled: content.clone(),
                content,
            });
        }
        Some(_) => return Err(Unmapped("group_box.title_placement")),
    }
    let Some(around) = g.title_padding else {
        return Ok(GroupBoxStyles {
            // The box's own space round its title stands for what the theme
            // leaves unstated.
            root,
            title: lettering,
            content: content_untitled.clone(),
            content_untitled,
        });
    };
    let [_, right, bottom, left] = padding;
    Ok(GroupBoxStyles {
        root: root.gap(px(0.0)),
        title: lettering
            .mt(px(around.top))
            .mr(px(around.right))
            .ml(px(around.left)),
        content: geometry::padding(
            StyleRefinement::default(),
            [Some(around.bottom), right, bottom, left],
        ),
        content_untitled,
    })
}

/// [`super::geometry::tag`].
pub(crate) fn tag(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let container = r.tag.container(WidgetState::NONE);
    let style = boxed(
        geometry::padding(StyleRefinement::default(), padding_of(&container)),
        &container,
        "tag.container(NONE).fill",
        "tag.container(NONE).stroke.color",
    )?;
    let label = r.tag.label(WidgetState::NONE);
    if label.stated.is_empty() {
        return Ok(style);
    }
    // A token may state its colour alone; its font is the body's.
    lettered(
        r,
        style,
        &r.typography.over_body(Some(&label)),
        "tag.label(NONE)",
    )
}

/// [`super::geometry::status_tag`].
pub(crate) fn status_tag(
    r: &ResolvedTheme,
    kind: native_theme::StatusKind,
) -> Mapped<StyleRefinement> {
    let container = r.badge.container(kind);
    let mut style = boxed(
        geometry::padding(StyleRefinement::default(), padding_of(&container)),
        &container,
        "badge.container.fill",
        "badge.container.stroke.color",
    )?;
    let [least_width, least_height] = container.min_size.map(|side| side.map(|v| px(v).into()));
    style.min_size.width = least_width;
    style.min_size.height = least_height;
    style.max_size.height = container.max_size[1].map(|most| px(most).into());
    let label = r.badge.label(kind);
    if label.stated.is_empty() {
        return Ok(style);
    }
    // A caption states its size, weight and line; its family is the body's.
    lettered(
        r,
        style,
        &r.typography.over_body(Some(&label)),
        "badge.label",
    )
}

/// [`super::geometry::sidebar`].
pub(crate) fn sidebar(r: &ResolvedTheme, window_width: Pixels) -> Mapped<StyleRefinement> {
    Ok(match r.sidebar.width {
        Some(width) => StyleRefinement::default().w(px(width.in_window(window_width.into()))),
        None => StyleRefinement::default(),
    })
}

/// The least height of a control of one line, `part` round `text`: the stated
/// one, or the line, the vertical padding and the stroke's two sides where
/// the theme states each and they come to more, as Breeze's field, 28 at
/// least, is 18 + 12 + 2 at 10 pt (kde-more.md K174). Where the text states
/// no line of its own the stated height stands: its line box is then the
/// platform's multiplier times its size, no measure of the control's. `None`
/// where the theme states no least height.
pub(crate) fn least_height(part: &PartStyle, text: &TextStyle) -> Option<f32> {
    let [top, _, bottom, _] = padding_of(part);
    let stroke = stroke_width_of(part);
    let laid: Option<f32> = [stated_line(text), top, bottom, stroke, stroke]
        .into_iter()
        .sum();
    part.min_size[1].map(|least| laid.map_or(least, |laid| least.max(laid)))
}

/// A single-line field's [`least_height`].
fn input_least_height(r: &ResolvedTheme) -> Option<f32> {
    least_height(
        &r.input.field(WidgetState::NONE),
        &r.input.text(WidgetState::NONE),
    )
}

/// The room round a combo box's field inside its box, top, right, bottom,
/// left: `combo_box.field(NONE).margin`, 0 on a side unstated, as Breeze
/// draws a plain `QComboBox`'s frame 1 inside its widget (kde-more.md K250,
/// K254).
///
/// # Errors
///
/// [`Unmapped`], naming the side, where the theme states a side that is
/// not a finite length of 0 or more.
#[cfg(feature = "widgets")]
pub(crate) fn combo_field_margin(r: &ResolvedTheme) -> Mapped<[f32; 4]> {
    super::margin_of(
        &r.combo_box.field(WidgetState::NONE),
        [
            "combo_box.field(NONE).margin.top",
            "combo_box.field(NONE).margin.right",
            "combo_box.field(NONE).margin.bottom",
            "combo_box.field(NONE).margin.left",
        ],
    )
}

/// [`combo_field_margin`], `None` on a side unstated: for
/// [`super::geometry::select`] and [`super::geometry::combobox`], which set
/// the stated sides alone.
///
/// # Errors
///
/// As [`combo_field_margin`].
fn combo_field_stated_margin(r: &ResolvedTheme) -> Mapped<[Option<f32>; 4]> {
    super::stated_margin_of(
        &r.combo_box.field(WidgetState::NONE),
        [
            "combo_box.field(NONE).margin.top",
            "combo_box.field(NONE).margin.right",
            "combo_box.field(NONE).margin.bottom",
            "combo_box.field(NONE).margin.left",
        ],
    )
}

/// The room round a push button's frame inside its box, top, right,
/// bottom, left: `button.body(NONE).margin`, `None` on a side unstated, as
/// Breeze draws a push button's frame 1 inside the box Qt lays (kde-more.md
/// K180, K261, K262); for [`super::geometry::button`], which sets the
/// stated sides alone.
///
/// # Errors
///
/// [`Unmapped`], naming the side, where the theme states a side that is
/// not a finite length of 0 or more.
fn button_body_stated_margin(r: &ResolvedTheme) -> Mapped<[Option<f32>; 4]> {
    super::stated_margin_of(
        &r.button.body(WidgetState::NONE),
        [
            "button.body(NONE).margin.top",
            "button.body(NONE).margin.right",
            "button.body(NONE).margin.bottom",
            "button.body(NONE).margin.left",
        ],
    )
}

/// [`title_bar`]'s refinement before its font: the window icon's lead
/// ([`crate::icons::title_bar_lead`]), and the bar's height,
/// `window.title_bar(normal).min_size[1]` (`WindowChrome::title_bar_height`),
/// where the theme states it, in place of gpui-component's
/// `TITLE_BAR_HEIGHT`, which its bar sets before the caller's refinement
/// (`title_bar.rs`, `RenderOnce for TitleBar`); unstated, gpui-component's
/// own. kde-breeze states 28, a maximized window's too (kde-more.md K914,
/// K988, K1036, K1050).
///
/// # Errors
///
/// [`Unmapped`] where the stated height is not a finite length of 0 or
/// more.
fn title_bar_frame(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let bar = kwin_flat(r, crate::icons::title_bar_lead(r))?;
    match r.window.title_bar_height(normal_window()) {
        Some(height) if height.is_finite() && height >= 0.0 => Ok(bar.h(px(height))),
        Some(_) => Err(Unmapped("window.title_bar(normal).min_size[1]")),
        None => Ok(bar),
    }
}

/// `bar`, a title bar's refinement of `r`, filled flat with
/// `window.title_bar(normal).fill` of `r` where `r` states KWin's decoration
/// (`window.window_icon_rule` `KWinDecoration`) and that fill, one colour, as
/// KWin's Breeze decoration fills its bar (kde-more.md K1037: no row of the
/// bar differs from its fill, active and inactive, light and dark), in place
/// of gpui-component's gradient; under any other rule, and where the fill is
/// unstated (an unread scheme colour, core's `OsColors::kde_title_bar_unread`),
/// `bar` as it is. [`title_bar`] gives it the theme it is called with, the
/// one resolved for an inactive window too, whose bar [`title_bar_inactive`]
/// then leaves flat.
///
/// # Errors
///
/// [`Unmapped`] where that fill is stated as layers of gradients.
fn kwin_flat(r: &ResolvedTheme, bar: StyleRefinement) -> Mapped<StyleRefinement> {
    if !kwin_decoration(r) {
        return Ok(bar);
    }
    let fill = crate::fill_of(
        &r.window.title_bar(normal_window()),
        "window.title_bar(normal).fill",
    )?;
    Ok(match fill {
        Some(fill) => bar.bg(fill),
        None => bar,
    })
}

/// `bar` lettered in `title`'s font at `r`'s line height, in `title`'s
/// colour where the theme states one; where it states none, a scheme colour
/// the reader could not read (core's `OsColors::kde_title_text_unread`), the
/// title keeps gpui-component's own colour, for which no colour stands in
/// ([`title_bar_unmapped`], [`title_bar_inactive_unmapped`] name it).
///
/// # Errors
///
/// [`Unmapped`] where `title` states no font gpui can letter it in.
fn title_text(
    bar: StyleRefinement,
    title: &TextStyle,
    r: &ResolvedTheme,
) -> Mapped<StyleRefinement> {
    let text = geometry::text(
        bar,
        &uncoloured_font(title, "window.title(normal)")?,
        line_height(r),
    );
    Ok(match text_color_of(title) {
        Some(color) => text.text_color(color),
        None => text,
    })
}

/// Whether `r` states KWin's decoration (`window.window_icon_rule`
/// `KWinDecoration`), under which [`kwin_flat`] fills the title bar flat.
fn kwin_decoration(r: &ResolvedTheme) -> bool {
    r.window.window_icon_rule == Some(native_theme::WindowIconRule::KWinDecoration)
}

/// The window's fill of `r`, `window.frame(normal).fill`: the `background`
/// gpui-component's title-bar gradient is mixed with, for
/// [`title_bar_inactive`].
///
/// # Errors
///
/// [`Unmapped`] where `r` states no fill of one colour there.
fn window_fill(r: &ResolvedTheme) -> Mapped<Hsla> {
    fill(
        &r.window.frame(normal_window()),
        "window.frame(normal).fill",
    )
}

/// [`super::geometry::title_bar_unmapped`]: the homes of `r`'s title bar
/// the theme leaves unstated (core's `OsColors::kde_title_bar_unread`,
/// `kde_title_text_unread`), each of which gpui-component's own stands in
/// for: the bar's fill (`ThemeColor::title_bar`, under KWin's decoration
/// too, [`kwin_flat`]), the title's colour ([`title_text`]), the bar's own
/// bottom line where it is stated in gradients alone
/// ([`super::title_bar_foot`]), and the window's frame line
/// (`window_border`, and `title_bar_border` where the bar states no line; a
/// line [`super::drawn_line`] cannot read leaves gpui-component's too).
pub(crate) fn title_bar_unmapped(r: &ResolvedTheme) -> Vec<Unmapped> {
    let normal = normal_window();
    let bar = r.window.title_bar(normal);
    let fill = (!bar.stated.contains(PartStated::FILL))
        .then_some(Unmapped("window.title_bar(normal).fill"));
    let title = text_color_of(&r.window.title(normal))
        .is_none()
        .then_some(Unmapped("window.title(normal).color"));
    let outline = r.window.frame(normal);
    let foot = super::title_bar_foot(&bar, &outline).err();
    let frame = super::drawn_line(&outline)
        .is_none()
        .then_some(Unmapped("window.frame(normal).stroke.color"));
    [fill, title, foot, frame].into_iter().flatten().collect()
}

/// [`super::geometry::title_bar_inactive_unmapped`]: the homes of the title
/// bar of `inactive`, the theme resolved for an inactive window, that it
/// leaves unstated, each of which gpui-component's own stands in for on an
/// inactive window's bar, never the active window's value: the bar's fill,
/// the title's colour and the line along the bar's foot
/// ([`inactive_halves`]), the bar's own where it states one and the frame's
/// else, at the inactive keys.
pub(crate) fn title_bar_inactive_unmapped(inactive: &ResolvedTheme) -> Vec<Unmapped> {
    let normal = normal_window();
    let bar = inactive.window.title_bar(normal);
    let fill = (!bar.stated.contains(PartStated::FILL))
        .then_some(Unmapped("window.title_bar(normal).fill, inactive"));
    let title = text_color_of(&inactive.window.title(normal))
        .is_none()
        .then_some(Unmapped("window.title(normal).color, inactive"));
    let foot = match super::title_bar_foot(&bar, &inactive.window.frame(normal)) {
        Ok(Some(_)) => None,
        Ok(None) => Some(Unmapped("window.frame(normal).stroke.color, inactive")),
        Err(_) => Some(Unmapped("window.title_bar(normal).stroke.color, inactive")),
    };
    [fill, title, foot].into_iter().flatten().collect()
}

/// gpui-component's own fill of a title bar under `r`, the theme the
/// connector installs: upstream's gradient (`title_bar.rs`,
/// `default_title_bar_background`) from the `title_bar` token
/// [`super::widget_colors`] installs, `window.title_bar(normal).fill` of `r`
/// or upstream's own where `r` states none, over the `background` it
/// installs, [`window_fill`]. [`title_bar_inactive`] sets it outright where
/// the theme resolved for an inactive window states no fill, so that a fill
/// [`title_bar`] of `r` set before (KWin's, flat) does not stand in.
///
/// # Errors
///
/// [`Unmapped`] where `r` states the title bar's fill as layers of
/// gradients, or no window fill of one colour.
fn components_title_bar(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let token = super::title_bar_fill(r)?.unwrap_or(super::upstream_colors(r).title_bar);
    Ok(geometry::title_bar_inactive_from(token, window_fill(r)?))
}

/// `bar`, an inactive window's title bar, given the halves of it `inactive`,
/// the theme resolved for an inactive window, states beside the fill
/// [`title_bar_inactive`] draws: the title's colour, `window.title(normal)`'s,
/// as [`title_text`] gives it; and the line along the bar's foot, which
/// gpui-component draws in `title_bar_border` (`title_bar.rs`, `border_b_1`),
/// as [`super::title_bar_foot`] reads it from `inactive`, else in
/// gpui-component's own `window_border`, as [`super::theme_color`] leaves
/// the installed token, no colour standing in. For an unstated title colour,
/// gpui-component's own, the `foreground` the connector installs from `r`'s
/// `colors.window.foreground` (`title_bar.rs`, `text_color`), so that a
/// colour [`title_bar`] of `r` set before does not stand in.
///
/// # Errors
///
/// [`Unmapped`] where the title's colour is unstated and `r` states no
/// `colors.window.foreground`.
fn inactive_halves(
    bar: StyleRefinement,
    r: &ResolvedTheme,
    inactive: &ResolvedTheme,
) -> Mapped<StyleRefinement> {
    let normal = normal_window();
    let line = super::title_bar_foot(
        &inactive.window.title_bar(normal),
        &inactive.window.frame(normal),
    )
    .ok()
    .flatten()
    .unwrap_or_else(|| super::upstream_colors(inactive).window_border);
    let bar = bar.border_color(line);
    let text = match text_color_of(&inactive.window.title(normal)) {
        Some(color) => color,
        None => hsla(stated(
            r.colors.window.foreground,
            "colors.window.foreground",
        )?),
    };
    Ok(bar.text_color(text))
}

/// `text`, a disabled control's label, for an element that fades the control
/// by `opacity`, its fill `own` at `DISABLED` and `rest` at rest: where that
/// is one opaque fill, which the opacity then dims too, the two fade as one,
/// as the widgets' disabled parts do (docs/platform-facts.md §2.1.6).
/// gpui fades each colour by itself, so the label is the opaque one that
/// gives over the window's background, at the inverse of the opacity, which
/// gpui multiplies it by.
fn faded_label(r: &ResolvedTheme, text: Hsla, [own, rest]: [Hsla; 2], opacity: f32) -> Hsla {
    let one = own == rest && own.a >= 1.0 && opacity > 0.0 && opacity < 1.0;
    let ground = r.colors.window.background.map(hsla);
    match ground.filter(|ground| one && ground.a >= 1.0) {
        Some(ground) => {
            let drawn = crate::colors::over(ground, text.opacity(opacity));
            Hsla {
                a: drawn.a / opacity,
                ..drawn
            }
        }
        None => text,
    }
}

/// `field` with its disabled text as [`faded_label`] fades it.
fn faded_field(r: &ResolvedTheme, field: geometry::FieldFill) -> geometry::FieldFill {
    let fills = [field.disabled_fill.unwrap_or(field.rest), field.rest];
    let text = faded_label(r, field.disabled_text, fills, field.disabled_opacity);
    geometry::FieldFill {
        disabled_text: text,
        ..field
    }
}

/// [`super::geometry::calendar`].
pub(crate) fn calendar(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    let container = &r.calendar.container;
    boxed(
        geometry::padding(StyleRefinement::default(), padding_of(container)),
        container,
        "calendar.container.fill",
        "calendar.container.stroke.color",
    )
}

/// A disabled text field's line: `input.field(DISABLED).stroke.color`, the
/// one at rest where no rule states it for `DISABLED`, or the `input` token's
/// `colors.window.border` where gpui cannot draw it. Upstream's own is halved
/// already, and `input.disabled_opacity` would fade it again.
fn disabled_field_line(r: &ResolvedTheme) -> Option<Hsla> {
    line_of(
        &r.input.field(WidgetState::DISABLED),
        "input.field(DISABLED).stroke.color",
    )
    .map(|(_, line)| line)
    .or_else(|| r.colors.window.border.map(hsla))
}

/// [`super::geometry::data_table_bordered`]: a stroke gpui has no one line
/// for is a line too.
pub(crate) fn data_table_bordered(r: &ResolvedTheme) -> Mapped<bool> {
    let container = r.list.container(WidgetState::NONE);
    Ok(container.stated.contains(PartStated::STROKE)
        && stroke_width_of(&container).is_none_or(|width| width > 0.0))
}

#[cfg(test)]
mod tests {
    use gpui::{AbsoluteLength, TestAppContext};
    use native_theme::{
        ButtonRule, CardRule, Color, DialogPatch, ExpanderPatch, ExpanderRule, ListRule, PartPatch,
        PopoverPatch, Preset, Scheme, Stroke, Theme, ThemeContext, ThemePatch, ToolbarRule,
        TooltipPatch, WidgetPatchMap,
    };

    use super::*;

    fn stroked(c: Color, from_state: PartStated) -> PartStyle {
        let mut part = PartStyle::default();
        part.stroke = Stroke::uniform(1.0, c);
        part.stated = PartStated::STROKE;
        part.from_state = from_state;
        part
    }

    /// `button.hover_border_color` in the default button's states: without a
    /// rule for `HOVER` the frame is the default body's, 0.7.2's fallback.
    #[test]
    fn a_default_hover_frame_without_a_state_rule_is_the_default_frame() -> Mapped<()> {
        let red = Color::rgb(1.0, 0.0, 0.0);
        let blue = Color::rgb(0.0, 0.0, 1.0);
        let default = stroked(blue, PartStated::default());
        assert_eq!(
            default_hover_frame(&stroked(red, PartStated::default()), &default),
            Some(hsla(blue))
        );
        assert_eq!(
            default_hover_frame(&stroked(red, PartStated::STROKE), &default),
            Some(hsla(red))
        );
        Ok(())
    }

    /// The line along a title bar's foot is the bar's own bottom line where
    /// it states a stroke, none where that side draws none, and the window's
    /// frame line where it states no stroke. No preset states a line there,
    /// so the parts are made here; without the bar's stroke read, each row
    /// gives the frame's colour.
    #[test]
    fn a_title_bars_foot_line_is_its_bottom_side() -> Mapped<()> {
        use native_theme::{Paint, StrokeAlign, StrokeSide};
        let red = Color::rgb(1.0, 0.0, 0.0);
        let blue = Color::rgb(0.0, 0.0, 1.0);
        let none = || StrokeSide {
            width: 0.0,
            paint: Paint::None,
        };
        let line = || StrokeSide {
            width: 1.0,
            paint: Paint::Solid(red),
        };
        let bar = |stroke: Stroke| {
            let mut part = stroked(red, PartStated::default());
            part.stroke = stroke;
            part
        };
        let frame = stroked(blue, PartStated::default());
        let foot = Stroke::sides(none(), none(), line(), none(), StrokeAlign::Inside);
        let top = Stroke::sides(line(), none(), none(), none(), StrokeAlign::Inside);
        let clear = Some(hsla(Color::TRANSPARENT));
        for (stroke, want) in [
            (Stroke::uniform(1.0, red), Some(hsla(red))),
            (foot, Some(hsla(red))),
            (top, clear),
            (Stroke::None, clear),
        ] {
            let bar = bar(stroke);
            assert_eq!(
                crate::mapping::title_bar_foot(&bar, &frame)?,
                want,
                "{:?}",
                bar.stroke
            );
        }
        let silent = PartStyle::default();
        assert_eq!(
            crate::mapping::title_bar_foot(&silent, &frame)?,
            Some(hsla(blue)),
            "a bar that states no stroke"
        );
        assert_eq!(crate::mapping::title_bar_foot(&silent, &silent)?, None);
        Ok(())
    }

    /// A calendar's box on a page has the stated fill, line, corners and the
    /// one padding side `calendar.container` states, and nothing of a theme
    /// that states none, so the Calendar keeps its own.
    #[test]
    fn a_calendars_box_has_what_the_theme_states_of_it() -> Mapped<()> {
        let mut r = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        r.calendar.container = PartStyle::default();
        assert_eq!(calendar(&r)?, StyleRefinement::default());
        let red = Color::rgb(1.0, 0.0, 0.0);
        let blue = Color::rgb(0.0, 0.0, 1.0);
        let mut part = stroked(blue, PartStated::default());
        part.fill = native_theme::Paint::Solid(red);
        part.corners = native_theme::Corners::uniform(5.0);
        part.padding.left = 7.0;
        part.stated =
            PartStated::FILL | PartStated::STROKE | PartStated::CORNERS | PartStated::PADDING_LEFT;
        r.calendar.container = part;
        let want = StyleRefinement::default()
            .bg(hsla(red))
            .border_1()
            .border_color(hsla(blue))
            .rounded(px(5.0))
            .pl(px(7.0));
        assert_eq!(calendar(&r)?, want);
        Ok(())
    }

    /// The label of a disabled Button, Input and Combobox on one opaque fill
    /// at rest and disabled, faded with it as one by the element's opacity
    /// over the window's background, and as the theme states it on the
    /// translucent fill adwaita gives each.
    #[test]
    fn a_disabled_label_fades_with_its_opaque_fill_as_one() -> Mapped<()> {
        use native_theme::{ComboBoxRule, InputRule, Paint};
        type Build = fn(&ResolvedTheme) -> Mapped<StyleRefinement>;
        let cases: [(&str, Build); 3] = [
            ("button", button_disabled),
            ("input", |r| input_fill(r, true)),
            ("combo box", |r| combo_box_fill(r, true)),
        ];
        let opaque = || PartPatch::new().fill(Paint::Solid(Color::rgb(0.2, 0.4, 0.8)));
        let patch = ThemePatch::new()
            .button(ButtonRule::new().body(opaque()))
            .input(InputRule::new().field(opaque()))
            .combo_box(ComboBoxRule::new().field(opaque()));
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let plain = Theme::preset(Preset::Adwaita).resolve(&ctx);
            let mut filled = plain.clone();
            filled.apply_patch(&patch);
            let ground = plain.colors.window.background.map(hsla);
            let ground = ground.ok_or(Unmapped("colors.window.background"))?;
            for (what, build) in cases {
                let at = format!("{what}, {:?}", ctx.scheme);
                let colour = |r| -> Mapped<(Hsla, f32)> {
                    let style = build(r)?;
                    let text = style.text.color.ok_or(Unmapped("the label's colour"))?;
                    Ok((text, style.opacity.ok_or(Unmapped("the opacity"))?))
                };
                let (stated, opacity) = colour(&plain)?;
                assert!(opacity < 1.0, "{at}: adwaita fades it");
                assert!(stated.a <= 1.0, "{at}: as stated on a translucent fill");
                let want = crate::colors::over(ground, stated.opacity(opacity));
                let (raised, _) = colour(&filled)?;
                let drawn = raised.opacity(opacity);
                let near = |a: f32, b: f32| (a - b).abs() <= 1.0 / 255.0;
                let (got, wanted) = (gpui::Rgba::from(drawn), gpui::Rgba::from(want));
                assert!(
                    near(got.r, wanted.r)
                        && near(got.g, wanted.g)
                        && near(got.b, wanted.b)
                        && near(got.a, 1.0),
                    "{at}: want {want:?}, drawn {drawn:?}"
                );
            }
        }
        Ok(())
    }

    /// A part patch that states the stroke as none.
    fn none() -> PartPatch {
        PartPatch::new().stroke(Stroke::None)
    }

    /// kde-breeze light with `patch` laid over it, installed through
    /// `crate::apply`: the theme the installed `NativeTheme` holds.
    fn installed(cx: &mut TestAppContext, patch: &ThemePatch) -> Mapped<ResolvedTheme> {
        let mut r = Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::default().with_scheme(Scheme::Light));
        r.apply_patch(patch);
        cx.update(|cx| {
            super::super::apply(&r, cx)?;
            cx.try_global::<crate::NativeTheme>()
                .and_then(|theme| theme.resolved(cx))
                .cloned()
                .ok_or(Unmapped("the installed 0.8.0 theme"))
        })
    }

    /// Whether `style` draws no line (0.8.0 spec §10, rule 2): its border colour
    /// transparent, and every border width it sets 0.
    fn draws_no_line(style: &StyleRefinement) -> bool {
        let w = &style.border_widths;
        let zero = Some(AbsoluteLength::Pixels(px(0.0)));
        style.border_color == Some(hsla(Color::TRANSPARENT))
            && [&w.top, &w.right, &w.bottom, &w.left]
                .into_iter()
                .all(|side| side.is_none() || *side == zero)
    }

    /// `patch`, installed, builds each refinement `build` gives with no line.
    fn built_with_no_line(
        cx: &mut TestAppContext,
        patch: &ThemePatch,
        build: impl Fn(&ResolvedTheme) -> Mapped<Vec<StyleRefinement>>,
    ) {
        let built = installed(cx, patch).and_then(|r| build(&r));
        assert!(
            built
                .as_ref()
                .is_ok_and(|styles| !styles.is_empty() && styles.iter().all(draws_no_line)),
            "{built:?}"
        );
    }

    /// A button body stroked as none in every state: the push button and the
    /// default button at rest are built with no line, the default button's
    /// hover frame is transparent, and so is the bordered button's hover
    /// edge where a rule states one (kde-breeze states none).
    #[gpui::test]
    fn a_button_stroked_as_none_is_built_with_no_line(cx: &mut TestAppContext) {
        let patch = ThemePatch::new().button(ButtonRule::new().body(none()));
        built_with_no_line(cx, &patch, |r| {
            let mut styles = vec![button(r)?];
            styles.extend(default_button_rest(r)?);
            Ok(styles)
        });
        let clear = hsla(Color::TRANSPARENT);
        let frames = installed(cx, &patch).and_then(|r| {
            Ok((
                hover_border(&r)?,
                default_button_states(&r)?.map(|states| states.hover_frame),
            ))
        });
        assert!(
            frames.as_ref().is_ok_and(
                |&(hover, frame)| hover.is_none_or(|h| h == clear) && frame == Some(clear)
            ),
            "{frames:?}"
        );
        let hovered =
            ThemePatch::new().button(ButtonRule::new().states(WidgetState::HOVER).body(none()));
        let edge = installed(cx, &hovered).and_then(|r| hover_border(&r));
        assert_eq!(edge, Ok(Some(clear)));
    }

    /// A list container stroked as none.
    #[gpui::test]
    fn a_list_stroked_as_none_is_built_with_no_line(cx: &mut TestAppContext) {
        let patch = ThemePatch::new().list(ListRule::new().container(none()));
        built_with_no_line(cx, &patch, |r| Ok(vec![list(r)?]));
    }

    /// A tooltip panel stroked as none.
    #[gpui::test]
    fn a_tooltip_stroked_as_none_is_built_with_no_line(cx: &mut TestAppContext) {
        let patch = ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().tooltip(TooltipPatch::new().panel(none())));
        built_with_no_line(cx, &patch, |r| Ok(vec![tooltip(r)?]));
    }

    /// A popover panel stroked as none.
    #[gpui::test]
    fn a_popover_stroked_as_none_is_built_with_no_line(cx: &mut TestAppContext) {
        let patch = ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().popover(PopoverPatch::new().panel(none())));
        built_with_no_line(cx, &patch, |r| Ok(vec![popover(r)?]));
    }

    /// Whether `style` sets every border width to 0, as a builder that sets
    /// only an edge's colour must where the stroke is none: upstream's width
    /// would otherwise stand.
    fn sets_every_width_to_0(style: &StyleRefinement) -> bool {
        let w = &style.border_widths;
        let zero = Some(AbsoluteLength::Pixels(px(0.0)));
        [&w.top, &w.right, &w.bottom, &w.left]
            .into_iter()
            .all(|side| *side == zero)
    }

    /// A dialog panel stroked as none: its edge transparent and 0 wide.
    #[gpui::test]
    fn a_dialog_stroked_as_none_is_built_with_no_line(cx: &mut TestAppContext) {
        let patch = ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().dialog(DialogPatch::new().panel(none())));
        built_with_no_line(cx, &patch, |r| Ok(vec![dialog(r)?]));
        let built = installed(cx, &patch).and_then(|r| dialog(&r));
        assert!(built.as_ref().is_ok_and(sets_every_width_to_0), "{built:?}");
    }

    /// A dialog panel stroked 3 px wide, unlike upstream's `border_1`: its
    /// edge is the stated colour at the stated width on every side.
    #[gpui::test]
    fn a_dialog_is_built_with_its_stated_stroke_width(cx: &mut TestAppContext) {
        let red = Color::rgb(1.0, 0.0, 0.0);
        let patch =
            ThemePatch::new().widget_rules(WidgetPatchMap::new().dialog(
                DialogPatch::new().panel(PartPatch::new().stroke(Stroke::uniform(3.0, red))),
            ));
        let built = installed(cx, &patch).and_then(|r| dialog(&r));
        let three = Some(AbsoluteLength::Pixels(px(3.0)));
        assert!(
            built.as_ref().is_ok_and(|style| {
                let w = &style.border_widths;
                style.border_color == Some(hsla(red))
                    && [&w.top, &w.right, &w.bottom, &w.left]
                        .into_iter()
                        .all(|side| *side == three)
            }),
            "{built:?}"
        );
    }

    /// A toolbar bar stroked as none.
    #[gpui::test]
    fn a_toolbar_stroked_as_none_is_built_with_no_line(cx: &mut TestAppContext) {
        let patch = ThemePatch::new().toolbar(ToolbarRule::new().bar(none()));
        built_with_no_line(cx, &patch, |r| Ok(vec![toolbar(r)?]));
    }

    /// A card container stroked as none.
    #[gpui::test]
    fn a_card_stroked_as_none_is_built_with_no_line(cx: &mut TestAppContext) {
        let patch = ThemePatch::new().card(CardRule::new().container(none()));
        built_with_no_line(cx, &patch, |r| Ok(vec![group_box_content(r)?]));
    }

    /// An expander container stroked as none: the accordion's edge
    /// transparent and 0 wide; a stroked one keeps upstream's width where
    /// the expander is framed, and is 0 wide where `frame_enabled` is
    /// `Some(false)`, as under kde-breeze (5605).
    #[gpui::test]
    fn an_accordion_stroked_as_none_is_built_with_no_line(cx: &mut TestAppContext) {
        let patch = ThemePatch::new().expander(ExpanderRule::new().container(none()));
        built_with_no_line(cx, &patch, |r| Ok(vec![accordion(r)?]));
        let built = installed(cx, &patch).and_then(|r| accordion(&r));
        assert!(built.as_ref().is_ok_and(sets_every_width_to_0), "{built:?}");
        let framed = ThemePatch::new()
            .widget_rules(WidgetPatchMap::new().expander(ExpanderPatch::new().frame_enabled(true)));
        let stroked = installed(cx, &framed).and_then(|r| accordion(&r));
        assert!(
            stroked
                .as_ref()
                .is_ok_and(|style| style.border_widths.top.is_none()),
            "{stroked:?}"
        );
        let breeze = installed(cx, &ThemePatch::new());
        assert_eq!(
            breeze.as_ref().map(|r| r.expander.frame_enabled),
            Ok(Some(false))
        );
        let unframed = breeze.and_then(|r| accordion(&r));
        assert!(
            unframed.as_ref().is_ok_and(sets_every_width_to_0),
            "{unframed:?}"
        );
    }

    /// `geometry::accordion_title` under kde-breeze: the header's stated
    /// height a least height, the height automatic, and the header's stated
    /// padding above and below (kde.md D24: the text's height and 2 above and
    /// below, at least 20), so a larger text grows the row; none left and
    /// right, where the content's inset is gpui-component's.
    #[test]
    fn an_accordion_title_is_a_least_height_with_its_padding() -> Mapped<()> {
        let r = Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::default().with_scheme(Scheme::Light));
        let header = r.expander.header(WidgetState::NONE);
        let least = stated(header.min_size[1], "expander.header(NONE).min_size[1]")?;
        let style = accordion_title(&r)?;
        assert_eq!(style.min_size.height, Some(px(least).into()));
        assert_eq!(style.size.height, Some(gpui::Length::Auto));
        let sides = crate::padding_of(&header);
        assert!(
            sides[0].is_some() && sides[2].is_some(),
            "kde-breeze states the header's padding above and below: {sides:?}"
        );
        let [top, _, bottom, _] = sides.map(|v| v.map(|v| px(v).into()));
        let p = &style.padding;
        assert_eq!(
            [p.top, p.right, p.bottom, p.left],
            [top, None, bottom, None]
        );
        for preset in Preset::ALL {
            let r = Theme::preset(*preset).resolve(&ThemeContext::light());
            let p = accordion_title(&r)?.padding;
            assert_eq!([p.right, p.left], [None, None], "{preset:?}");
        }
        Ok(())
    }

    /// kde-breeze places its dialog in the middle of the window (K65), adwaita
    /// too (gnome-rows.md GN-14); material-3 states no place, and component's
    /// tenth-down stays.
    #[test]
    fn dialog_placement_is_centred_where_stated_and_none_unstated() -> Mapped<()> {
        let at = |preset| {
            let r = Theme::preset(preset).resolve(&ThemeContext::light());
            dialog_placement(&r)
        };
        assert_eq!(at(Preset::KdeBreeze)?, Some(true));
        assert_eq!(at(Preset::Adwaita)?, Some(true));
        assert_eq!(at(Preset::Material3)?, None);
        Ok(())
    }

    /// A list stands in no line of its own under adwaita and windows-11,
    /// which state none, and under macOS, which states no stroke; under
    /// kde-breeze, material-3 and ios-13 it stands in one.
    #[test]
    fn a_data_table_has_a_line_where_the_list_states_one() -> Mapped<()> {
        for (preset, lined) in [
            (Preset::KdeBreeze, true),
            (Preset::Material3, true),
            (Preset::Ios13, true),
            (Preset::Adwaita, false),
            (Preset::Windows11, false),
            (Preset::MacosMonterey, false),
            (Preset::MacosTahoe, false),
            (Preset::MacosGoldenGate, false),
        ] {
            let r = Theme::preset(preset).resolve(&ThemeContext::light());
            assert_eq!(data_table_bordered(&r)?, lined, "{preset:?}");
        }
        Ok(())
    }

    /// The dialog's refinement carries `dialog.panel`'s stated shadow, K12's
    /// one layer under kde-breeze, as gpui takes it.
    #[test]
    fn the_dialog_carries_its_stated_shadow() -> Mapped<()> {
        let r = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let style = dialog(&r)?;
        assert!(
            shadows_of(&r.dialog.panel).is_some_and(|s| s.len() == 1),
            "kde-breeze states one dialog shadow"
        );
        assert_eq!(style.box_shadow, shadows_of(&r.dialog.panel));
        Ok(())
    }

    /// `geometry::button` lays `button.body(NONE).margin` round the frame,
    /// 1 a side under kde-breeze (K180, K262) and 0 under adwaita (GN-38,
    /// GN-91.17), and sets no side where a preset states none, as
    /// material-3, so a margin the caller gave stands; the same for
    /// `geometry::select`'s and `geometry::combobox`'s
    /// `combo_box.field(NONE).margin` (K250, K254; GN-91.11).
    #[test]
    fn the_button_keeps_its_stated_margin_round_its_frame() -> Mapped<()> {
        type Builder = fn(&ResolvedTheme) -> Mapped<StyleRefinement>;
        let sides = |v: f32| {
            StyleRefinement::default()
                .mt(px(v))
                .mr(px(v))
                .mb(px(v))
                .ml(px(v))
                .margin
        };
        let builders: [(&str, Builder); 3] = [
            ("button", button),
            ("select", select),
            ("combobox", combobox),
        ];
        for (name, builder) in builders {
            let margin = |preset| -> Mapped<_> {
                let r = Theme::preset(preset).resolve(&ThemeContext::light());
                Ok(builder(&r)?.margin)
            };
            assert_eq!(margin(Preset::KdeBreeze)?, sides(1.), "{name}");
            assert_eq!(margin(Preset::Adwaita)?, sides(0.), "{name}");
            assert_eq!(
                margin(Preset::Material3)?,
                StyleRefinement::default().margin,
                "{name}"
            );
        }
        Ok(())
    }

    /// `geometry::toolbar_button_rest` lays `toolbar.button(NONE).margin`
    /// round the frame, 1 a side under kde-breeze (K149), 0 a side under
    /// adwaita (GN-51).
    #[test]
    fn a_toolbar_button_keeps_its_stated_margin_round_its_frame() -> Mapped<()> {
        let margin = |preset| -> Mapped<_> {
            let r = Theme::preset(preset).resolve(&ThemeContext::light());
            Ok(toolbar_button_rest(&r)?.margin)
        };
        let sides = |v: f32| {
            StyleRefinement::default()
                .mt(px(v))
                .mr(px(v))
                .mb(px(v))
                .ml(px(v))
                .margin
        };
        assert_eq!(margin(Preset::KdeBreeze)?, sides(1.));
        assert_eq!(margin(Preset::Adwaita)?, sides(0.));
        Ok(())
    }
}
