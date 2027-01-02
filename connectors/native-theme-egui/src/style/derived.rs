//! The derived formulas of spec §6.5–§6.14: the sinks no leaf reaches by a straight copy.
//!
//! Every function is total. A non-finite leaf takes egui's own value — the one the style being
//! built already carries at that sink (§6, §7.2) — and is reported once with
//! `Note::ValueSanitised`; a global token the base style also reads (`layout.corner_radius`)
//! is reported by `base_style`, so a formula that reads one substitutes silently. Every length then passes `clamp_length`. The
//! numeric literals are §6.17's structural constants (`0.0`, `1.0`) and its cited exemptions
//! (`0.5`, `0.8`, `1.25`, `2.5`, `2.0`, `3.0`, `4.0 / 3.0`), each named at its use.

use crate::convert::{
    Rgba, clamp_length, finite_or, i8_from_f32_saturating, to_color32, to_corner_radius, to_margin,
};
use crate::style::base::{BaseSource, Read, Sides};
use crate::style::cells::{
    CellSource, ExpanderCell, FrameLine, MarkRoom, SpinnerCell, SplitterCell, ToolbarCell,
};
use crate::style::states::Unstated;
use crate::style::{note_transparent_fill, push_note};
use crate::{Note, Role};

fn sanitised(path: &'static str, notes: &mut Vec<Note>) {
    push_note(notes, Note::ValueSanitised { path });
}

/// The derived writes of the base style: D1 (§6.5), D5 (§6.9) and the two shadow gates (§6.14,
/// §5.9). Called last in `base_style`, over the values it wrote.
pub(crate) fn apply_base(style: &mut egui::Style, src: &BaseSource, notes: &mut Vec<Note>) {
    if let (Some(groove), Some(thumb)) = (src.groove_width, src.thumb_width) {
        let widened = src.widened_bar.unwrap_or([groove, thumb]);
        let widened = src.overlay_scrollbar.then_some(widened);
        let written = scrollbar_widths(style, groove, thumb, widened, notes);
        if let Some(margin) = src.thumb_margin.filter(|_| written) {
            scrollbar_margin(style, margin, notes);
        }
    }
    let [_, _, pressed] = src.thumb;
    if let Some(pressed) = pressed {
        pressed_thumb(style, pressed, notes);
    }
    // §6.14: the colour is `base_style`'s, egui's geometry kept; `false` is exactly
    // `Shadow::NONE`. `window_shadow`'s owner is the window's own border, `popup_shadow`'s the
    // global one (§5.9).
    let v = &mut style.visuals;
    if !src.window_shadow {
        v.window_shadow = egui::Shadow::NONE;
    }
    if !src.popup_shadow {
        v.popup_shadow = egui::Shadow::NONE;
    }
}

/// The derived writes of one role cell, called last in `role_cell`; a role with none
/// returns at once.
pub(crate) fn apply_role(
    role: Role,
    style: &mut egui::Style,
    src: &CellSource,
    row_height: Option<f32>,
    unstated: Unstated<'_>,
    notes: &mut Vec<Note>,
) {
    match role {
        Role::Scrollbar => {
            if let Some(r) = src.scrollbar.radius {
                scrollbar_radii(style, r, notes);
            }
            if let [_, _, Some(pressed)] = src.scrollbar.thumb {
                pressed_thumb(style, pressed, notes);
            }
        }
        Role::Slider => {
            if let Some(d) = src.slider.thumb_diameter {
                slider_geometry(style, d, row_height, notes);
            }
            if let Some(r) = src.slider.radius {
                slider_rail_radius(style, r, notes);
            }
            slider_thumb_colours(style, src.slider.thumb, unstated, notes);
        }
        Role::Spinner => spinner_size(style, &src.spinner, notes),
        Role::Splitter => {
            splitter_strokes(style, &src.splitter, unstated, notes);
            splitter_grab(style, &src.splitter, notes);
        }
        Role::Toolbar => toolbar_bar_height(style, &src.toolbar, notes),
        Role::ComboBox => combo_box_arrow_area(style, src.combo_box.arrow_area, notes),
        Role::Expander => {
            expander_arrow_size(style, src.expander.arrow, notes);
            expander_leading_padding(style, &src.expander, notes);
        }
        Role::Checkbox => mark_size(style, &src.checkbox.mark_room, notes),
        Role::Radio => {
            mark_size(style, &src.radio.mark_room, notes);
            hold_circle(&mut style.visuals.widgets, [0.0; 5]);
        }
        _ => {}
    }
}

// ---- D1: scrollbar groove and thumb widths (§6.5) ---------------------------------------------

/// The layout reserves the platform groove while the painted bar is the thumb, centred in it
/// unless the theme states its margin ([`scrollbar_margin`]):
/// `allocated_width()` is `bar_inner_margin + bar_width + bar_outer_margin`
/// (`egui/src/style.rs:656-662`). The finiteness test runs on both leaves before any arithmetic:
/// a non-finite width leaves the whole `ScrollStyle` as the starting style has it — egui's
/// `ScrollStyle::floating()`, its `Default` (`egui/src/style.rs:585-589`) — never a `0.0` bar.
/// Both widths must be stated: [`apply_base`] calls this only then. Whether it wrote them.
///
/// `widened` is the groove and the thumb under the pointer of a bar laid over the content, `None`
/// for one beside it. egui paints such a bar's groove and thumb in one width, from
/// `floating_width` at rest to `bar_width` under the pointer, `bar_outer_margin` from the view's
/// edge in both: the thumb's widths, as far from the edge as the widened one is, centred in its
/// groove. `bar_inner_margin`, which egui does not read there, is what of that groove is left
/// beside it (`scroll::Bar::groove`).
fn scrollbar_widths(
    style: &mut egui::Style,
    groove: (f32, &'static str),
    thumb: (f32, &'static str),
    widened: Option<[(f32, &'static str); 2]>,
    notes: &mut Vec<Note>,
) -> bool {
    let mut finite = true;
    for (width, path) in [groove, thumb]
        .into_iter()
        .chain(widened.into_iter().flatten())
    {
        if !width.is_finite() {
            sanitised(path, notes);
            finite = false;
        }
    }
    if !finite {
        return false;
    }
    let across = |(groove, _): (f32, &str), (thumb, _): (f32, &str)| {
        let g = clamp_length(groove);
        let thumb = clamp_length(thumb).min(g); // the thumb is never wider than the groove
        (thumb, (g - thumb) * 0.5) // 0.5: the midpoint (§6.17); finite and >= 0.0, as g and thumb are
    };
    let (thumb, pad) = across(groove, thumb);
    let scroll = &mut style.spacing.scroll;
    if let Some([groove, wide]) = widened {
        let (wide, pad) = across(groove, wide);
        scroll.floating = true; // `:503`
        scroll.floating_allocated_width = 0.0; // `:535`: `ScrollStyle::floating()`'s own value; reserves nothing
        scroll.floating_width = thumb; // `:527`: idle thickness
        scroll.bar_width = wide; // `:512`: hover thickness and hit target
        scroll.bar_inner_margin = pad; // `:518`
        scroll.bar_outer_margin = pad; // `:522`
    } else {
        scroll.floating = false;
        scroll.bar_width = thumb; // `:512`
        scroll.bar_inner_margin = pad; // `:518`
        scroll.bar_outer_margin = pad; // `:522`
    }
    true
}

/// The thumb `margin` from the view's edge, in the room [`scrollbar_widths`] left beside it in
/// its groove, or as far as that goes. egui has one margin for both bars, the upright one's here;
/// a margin that is not finite leaves the thumb in the middle.
fn scrollbar_margin(
    style: &mut egui::Style,
    (margin, path): (f32, &'static str),
    notes: &mut Vec<Note>,
) {
    if !margin.is_finite() {
        sanitised(path, notes);
        return;
    }
    let scroll = &mut style.spacing.scroll;
    let free = scroll.bar_inner_margin + scroll.bar_outer_margin;
    let outer = clamp_length(margin).min(free);
    scroll.bar_outer_margin = outer; // `:522`
    scroll.bar_inner_margin = free - outer; // `:518`
}

// ---- D5, D6, D7: the remaining indicator fallbacks (§6.9) --------------------------------------

/// The pressed thumb's colour (the pressed thumb, or the hovered one where the platform states
/// none), with the place a note names it by, into `active.bg_fill`. Written as given (C17): the
/// thumb sits on a trough egui also paints.
fn pressed_thumb(style: &mut egui::Style, (c, path): (Rgba, &'static str), notes: &mut Vec<Note>) {
    let c = to_color32(c);
    note_transparent_fill(c, path, notes);
    style.visuals.widgets.active.bg_fill = c;
}

/// The hovered and pressed handle: the hovered thumb, or the resting one where the platform
/// states none — the one route by which the resting thumb reaches the screen (§5.5) —; the
/// pressed thumb, or what `unstated` gives. A thumb the theme states none of keeps the entries'
/// own; under rule 0 an unstated hover or press takes egui's own where egui's entries change
/// the fill.
fn slider_thumb_colours(
    style: &mut egui::Style,
    [rest, hover, press]: [Read<Rgba>; 3],
    unstated: Unstated<'_>,
    notes: &mut Vec<Note>,
) {
    let w = &mut style.visuals.widgets;
    let own = |e: &egui::style::WidgetVisuals| e.bg_fill;
    let mut written = |(c, path): (Rgba, &'static str)| {
        let c = to_color32(c);
        note_transparent_fill(c, path, notes);
        c
    };
    let rest_fill = rest.map_or(w.hovered.bg_fill, |(c, _)| to_color32(c));
    let hovered = match hover {
        Some(hover) => written(hover),
        None => {
            if let Some(rest) = rest {
                written(rest);
            }
            unstated.hovered(rest_fill, own)
        }
    };
    let active = press.map_or_else(|| unstated.active(rest_fill, own), &mut written);
    w.hovered.bg_fill = hovered;
    w.active.bg_fill = active;
}

/// The splitter's three lines (`egui/src/containers/panel.rs:906-911`), one width: the resting
/// line, the hover line and the drag line, the last in the pressed colour, else what `unstated`
/// gives for it (0.8.0 spec §10, rule 0). The stroke width rule (§7.2) applies to the width: a
/// non-finite `divider_width` keeps each stroke's own width, the colours are still
/// written, and the leaf is reported. Each of the three where stated.
fn splitter_strokes(
    style: &mut egui::Style,
    sp: &SplitterCell,
    unstated: Unstated<'_>,
    notes: &mut Vec<Note>,
) {
    if let Some((width, path)) = sp.width
        && !width.is_finite()
    {
        sanitised(path, notes);
    }
    let w = &mut style.visuals.widgets;
    let line = |own: egui::Stroke, color: Option<Rgba>| {
        let width = sp
            .width
            .map_or(own.width, |(v, _)| clamp_length(finite_or(v, own.width)));
        egui::Stroke::new(width, color.map_or(own.color, to_color32))
    };
    let rest = w.active.fg_stroke.color;
    w.noninteractive.bg_stroke = line(w.noninteractive.bg_stroke, sp.color);
    w.hovered.fg_stroke = line(w.hovered.fg_stroke, sp.hover);
    let own = |e: &egui::style::WidgetVisuals| e.fg_stroke.color;
    let drag = sp
        .pressed
        .map_or_else(|| unstated.active(rest, own), to_color32);
    w.active.fg_stroke = egui::Stroke::new(w.hovered.fg_stroke.width, drag);
}

/// The strip the pointer takes hold of the splitter in, `splitter.grab_width` and at least the
/// divider's own width: egui reaches as far to each side of the panel's edge as
/// `resize_grab_radius_side` states (egui 0.38.1 `src/containers/panel.rs`), so half the strip.
/// Where the theme states none egui's own reach stands; a non-finite one keeps it too, and is
/// reported.
fn splitter_grab(style: &mut egui::Style, sp: &SplitterCell, notes: &mut Vec<Note>) {
    let Some((grab, path)) = sp.grab else {
        return;
    };
    if !grab.is_finite() {
        sanitised(path, notes);
        return;
    }
    let strip = match sp.width {
        Some((divider, _)) if divider.is_finite() => grab.max(divider),
        _ => grab,
    };
    style.interaction.resize_grab_radius_side = 0.5 * clamp_length(strip);
}

// ---- D2: slider thumb diameter (§6.6) ----------------------------------------------------------

/// egui's knob chain (`egui/src/widgets/slider.rs:957-959`, `:885`, `:815`): `thickness` is the
/// Body row height floored at `interact_size.y`, the handle radius `thickness / 2.5`, the disc
/// `handle_r + expansion` and its outline tessellated outside that. The atlas sets
/// `interact_size.y = 1.25 · d` (the reciprocal of egui's `0.8`) and each state's `expansion`
/// less that state's own outline width so the painted knob, outline included, is `slider.thumb(NONE).min_size[0]` across at every text
/// size; `row` is the Body row height of §6.15, `Some` only when finite and positive.
fn slider_geometry(
    style: &mut egui::Style,
    (d, path): (f32, &'static str),
    row: Option<f32>,
    notes: &mut Vec<Note>,
) {
    // the starting style's value: the base style's `button.body(NONE).min_size[1]` in a cell
    let base_y = style.spacing.interact_size.y;
    style.spacing.interact_size.y = if d.is_finite() {
        clamp_length(1.25 * d) // 0.8 · (1.25 d) == d; `slider.rs:885` (§6.17)
    } else {
        sanitised(path, notes);
        base_y
    };
    let e = match row {
        Some(h) if d.is_finite() => {
            let thickness = h.max(style.spacing.interact_size.y); // `slider.rs:957-959`
            // 0.8 and 0.5: egui's chain and a midpoint (§6.17); `.min(0.0)` only ever shrinks
            ((clamp_length(d) - 0.8 * thickness) * 0.5).min(0.0)
        }
        _ => 0.0, // no row height, or no finite diameter: exact wherever the floor does not bite
    };
    let wv = &mut style.visuals.widgets;
    for entry in [
        &mut wv.noninteractive,
        &mut wv.inactive,
        &mut wv.hovered,
        &mut wv.active,
        &mut wv.open,
    ] {
        // the entry's own outline width (finite, >= 0.0), which egui widens in a state the
        // theme states no width for (0.8.0 spec §10, rule 0), so the knob keeps its diameter there
        entry.expansion = e - entry.fg_stroke.width;
    }
}

// ---- D3: spinner size (§6.7) -------------------------------------------------------------------

/// `Spinner` allocates `vec2(size, size)` exactly (`egui/src/widgets/spinner.rs:65-68`), so the
/// minimum collapses to a `max`. Each operand passes `finite_or` **before** the `max`, because
/// `f32::max` would silently drop a `NaN` instead of reporting it; the diameter's fallback is
/// the starting style's `interact_size.y` (the base style's `button.body(NONE).min_size[1]` in a
/// cell), the
/// minimum's the `0.0` egui has as no floor (§6.17).
/// Written where the diameter is stated; an unstated minimum is no floor.
fn spinner_size(style: &mut egui::Style, sp: &SpinnerCell, notes: &mut Vec<Note>) {
    let Some((diameter, diameter_path)) = sp.diameter else {
        return;
    };
    let base_y = style.spacing.interact_size.y;
    if !diameter.is_finite() {
        sanitised(diameter_path, notes);
    }
    let d = finite_or(diameter, base_y);
    let size = match sp.min_diameter {
        Some((min, path)) => {
            if !min.is_finite() {
                sanitised(path, notes);
            }
            d.max(finite_or(min, 0.0))
        }
        None => d,
    };
    style.spacing.interact_size.y = clamp_length(size);
}

// ---- D4: corner radii with no native source (§6.8) ---------------------------------------------

/// The scrollbar's handle and trough radii, from `scrollbar.thumb(NONE).corners`; no cap, since
/// the tessellator clamps a radius to half the painted rect (`epaint/src/tessellator.rs:638-642`).
/// A non-finite radius keeps each sink's own value through `to_corner_radius` and is reported
/// at its home.
fn scrollbar_radii(style: &mut egui::Style, (r, path): (f32, &'static str), notes: &mut Vec<Note>) {
    if !r.is_finite() {
        sanitised(path, notes);
    }
    let w = &mut style.visuals.widgets;
    for entry in [&mut w.inactive, &mut w.hovered, &mut w.active] {
        entry.corner_radius = to_corner_radius(entry.corner_radius, r);
    }
}

/// The slider rail's radius, `slider.track(NONE).corners`, capped at half the rail height the
/// scope carries (`spacing.slider_rail_height`, finite by §6's rule): the rail is trailing-fill
/// geometry too (`egui/src/widgets/slider.rs:792`, `:795`). `0.5` is the definition of a fully
/// rounded end. Unstated, egui's own radius stays.
fn slider_rail_radius(
    style: &mut egui::Style,
    (r, path): (f32, &'static str),
    notes: &mut Vec<Note>,
) {
    let cap = style.spacing.slider_rail_height * 0.5;
    let fit = if r.is_finite() {
        r.max(0.0).min(cap)
    } else {
        sanitised(path, notes);
        r
    }; // a non-finite radius passes through
    let w = &mut style.visuals.widgets;
    w.inactive.corner_radius = to_corner_radius(w.inactive.corner_radius, fit);
}

// ---- R-BAR: toolbar bar height (§6.10) ---------------------------------------------------------

/// `Panel::show` sizes a top panel as `interact_size.y + frame.total_margin().sum().y`
/// (`egui/src/containers/panel.rs:1068-1073`), the frame being the one `resolve_frame` builds
/// from this scope (`:947-965`): egui's `side_top_panel` preset with the toolbar's padding and
/// the line its frame draws where it draws the bar's stated stroke — the same frame
/// `frames::surface_frame` builds for `Surface::Panel(PanelSide::Top)` — plus the
/// separator room it reserves in the outer margin, `noninteractive.bg_stroke.width.round() as
/// i8` (`:961-965`). So the stated height, less all of that, is what the scope's
/// `interact_size.y` must hold.
fn toolbar_bar_height(style: &mut egui::Style, tb: &ToolbarCell, notes: &mut Vec<Note>) {
    let Some((h, path)) = tb.bar_height else {
        return; // S2: no stated height; egui's own sizing stands
    };
    if !h.is_finite() {
        sanitised(path, notes);
        return; // egui's own value: what the style carries
    }
    let mut frame = egui::Frame::side_top_panel(style);
    // A non-finite padding side keeps the preset's; `frames::surface_frame` reports it.
    let mut inner = to_margin(frame.inner_margin, tb.padding.values);
    // The line the bar's frame draws where it draws its stated stroke (`frames::bar_like`): its
    // outline, or its sided lines in the inner margin beside the padding, each sum a whole point.
    match tb.frame_line {
        Some(FrameLine::Outline(width)) => frame.stroke.width = clamp_length(finite_or(width, 0.0)),
        Some(FrameLine::Sides([top, bottom])) => {
            for (side, line) in [(&mut inner.top, top), (&mut inner.bottom, bottom)] {
                if let Some(width) = line {
                    *side = i8_from_f32_saturating(f32::from(*side) + width);
                }
            }
        }
        None => {}
    }
    // the panel reserves no separator room where it shows no separator line, its frame drawing
    // the line or the scope's line the toolbar separator's
    // (`NativeThemeUiExt::native_separator_line`)
    let separator = if tb.panel_line {
        f32::from(i8_from_f32_saturating(
            style.visuals.widgets.noninteractive.bg_stroke.width,
        ))
    } else {
        0.0
    };
    let total_v = f32::from(inner.top)
        + f32::from(inner.bottom)
        + 2.0 * frame.stroke.width // a stroke has two sides: `Frame::total_margin`, `egui/src/containers/frame.rs:327-331` (§6.17)
        + f32::from(frame.outer_margin.top)
        + f32::from(frame.outer_margin.bottom)
        + separator;
    style.spacing.interact_size.y = clamp_length(h - total_v);
}

// ---- R-ARROW and the checkbox mark's inset (§6.11) ---------------------------------------------

/// The painted triangle is the icon rect scaled by `0.75`
/// (`egui/src/containers/collapsing_header.rs:342`), the rect being `icon_width_inner` square
/// (`egui/src/style.rs:477-478`); `4.0 / 3.0` is that scaling's reciprocal (§6.17). The
/// finiteness test comes first: `clamp_length` would turn a `NaN` into `0.0`, not egui's value.
fn expander_arrow_size(style: &mut egui::Style, arrow: Read<f32>, notes: &mut Vec<Note>) {
    let Some((size, path)) = arrow else {
        return;
    };
    if size.is_finite() {
        style.spacing.icon_width_inner = clamp_length(size * (4.0 / 3.0));
    } else {
        sanitised(path, notes);
    }
}

/// `expander.header(NONE).padding.left`: the header's arrow sits that far inside the border. egui
/// centres the arrow on `indent / 2` from the header's left edge
/// (`egui/src/containers/collapsing_header.rs:586-589`) and starts the title at `indent`
/// (`:516`); the arrow is `arrow_icon_size` square after R-ARROW above. So the arrow's left
/// edge is the padding plus the border's width in where `expander.frame_enabled` is true —
/// the platform's padding lies inside its border (`padding_with_border`) — and the padding
/// alone elsewhere, the header drawing no outline (`expander_padding_border`, M9-178), where
/// `indent` is twice that plus the arrow. egui ties
/// the rest to the same field: the title starts that padding after the arrow, and the
/// expanded body is indented by `indent` (`:164`, `egui/src/ui.rs:2253`), neither of which
/// the theme states. Written only where the side is stated and the arrow's size is finite
/// (a non-finite one is reported by R-ARROW); an unstated side keeps egui's own `indent`.
fn expander_leading_padding(style: &mut egui::Style, x: &ExpanderCell, notes: &mut Vec<Note>) {
    let [_, _, _, left] = x.padding.values;
    if left.is_some_and(|v| !v.is_finite()) {
        let [_, _, _, path] = x.padding.paths;
        sanitised(path, notes);
        return;
    }
    let [_, _, _, outside_left] = x.outside_padding();
    let (Some(left), Some((arrow, _))) = (outside_left, x.arrow) else {
        return;
    };
    if arrow.is_finite() {
        style.spacing.indent = clamp_length(2.0 * left + arrow);
    }
}

/// egui's radio dot is a circle of radius `small_icon_rect.width() / 3.0`, `small_icon_rect`
/// being `icon_width_inner` square (egui 0.38.0 `src/widgets/radio_button.rs`, `src/style.rs`,
/// `Spacing::icon_rectangles`): the divisor, egui's own.
const EGUI_DOT_DIVISOR: f32 = 3.0;

/// The mark's size, `icon_width_inner`: the box less the padding, or the dot's width across as
/// egui sizes one.
fn mark_size(style: &mut egui::Style, room: &MarkRoom, notes: &mut Vec<Note>) {
    match room {
        MarkRoom::Padding(p) => checkbox_mark_inset(style, p, notes),
        MarkRoom::Dot(Some((dot, _))) if dot.is_finite() => {
            style.spacing.icon_width_inner = clamp_length(EGUI_DOT_DIVISOR * 0.5 * dot);
        }
        MarkRoom::Dot(Some((_, path))) => sanitised(path, notes),
        MarkRoom::Dot(None) => {}
    }
}

/// The width of each entry's outline, in the order [`hold_circle`] reads them in.
pub(crate) fn line_widths(w: &egui::style::Widgets) -> [f32; 5] {
    [
        &w.noninteractive,
        &w.inactive,
        &w.hovered,
        &w.active,
        &w.open,
    ]
    .map(|e| e.bg_stroke.width)
}

/// Moves each entry's `expansion` in by what its outline has gained on the width it had
/// `before`, so that the radio's circle keeps its outer edge: egui draws it with a radius of half
/// `icon_width` and the state's `expansion`, and epaint strokes a circle outside its radius (egui
/// 0.38.0 `src/widgets/radio_button.rs`, epaint 0.38.0 `src/tessellator.rs`). With no width
/// before it, the outline lies inside the indicator's width, as the check box's does.
pub(crate) fn hold_circle(w: &mut egui::style::Widgets, before: [f32; 5]) {
    let entries = [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ];
    for (entry, before) in entries.into_iter().zip(before) {
        entry.expansion += before - entry.bg_stroke.width;
    }
}

/// The mark spans a `check_size` square centred in the `icon_width` box
/// (`egui/src/widget_style.rs:180`, `egui/src/widgets/checkbox.rs:132-133`), so the padding —
/// the mark's inset — is the box less the mean of the two pairs' insets, written only where all
/// four sides are stated. `icon_width` is read back from the cell, where it is already
/// `checkbox.indicator(NONE).min_size[0]` after its own rule (§5.3).
fn checkbox_mark_inset(style: &mut egui::Style, p: &Sides, notes: &mut Vec<Note>) {
    let [Some(top), Some(r), Some(b), Some(l)] = p.values else {
        return; // a side unstated: egui's own value stands, and nothing is reported
    };
    let [top_path, right_path, bottom_path, left_path] = p.paths;
    let sides = [
        (left_path, l),
        (right_path, r),
        (top_path, top),
        (bottom_path, b),
    ];
    let mut finite = true;
    for (path, v) in sides {
        if !v.is_finite() {
            sanitised(path, notes);
            finite = false;
        }
    }
    if !finite {
        return;
    }
    let inset = f32::midpoint(l, r) + f32::midpoint(top, b); // §7.2's midpoint: overflow-free per pair
    style.spacing.icon_width_inner = clamp_length(style.spacing.icon_width - inset);
}

// ---- the combo-box arrow area (§6.12) ----------------------------------------------------------

/// egui reserves `icon_spacing + icon_width` for the arrow
/// (`egui/src/containers/combo_box.rs:355`, `:360`); `icon_width` is read back from the cell,
/// where it is already `combo_box.chevron(NONE).size` after its rule (§5.4).
fn combo_box_arrow_area(style: &mut egui::Style, area: Read<f32>, notes: &mut Vec<Note>) {
    let Some((w, path)) = area else {
        return; // S2: no stated width; the base style's gap stands
    };
    if !w.is_finite() {
        sanitised(path, notes);
        return;
    }
    style.spacing.icon_spacing = clamp_length(w - style.spacing.icon_width);
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use native_theme::{Preset, ResolvedTheme, Theme, ThemeContext};

    use super::*;
    use crate::Unmapped;
    use crate::atlas::SchemeStyles;
    use crate::convert::{clamp_length, to_color32, to_margin, to_shadow};
    use crate::mapping::build::{base_source, cell_source, sources};
    use crate::style::base::base_style_from;
    use crate::style::{SchemeInput, compile_from};
    use crate::{AccessibilityPreferences, Note, Role, RoleVariant, Surface};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    /// The homes `base_source` and `cell_source` read the formulas' inputs at.
    const GROOVE: &str = "scrollbar.track(NONE; orientation=Vertical).min_size[0]";
    const THUMB: &str = "scrollbar.thumb(NONE; orientation=Vertical).min_size[0]";
    const WIDE_GROOVE: &str =
        "scrollbar.track(HOVER|HOVER_WITHIN; orientation=Vertical).min_size[0]";
    const WIDE_THUMB: &str =
        "scrollbar.thumb(HOVER|HOVER_WITHIN; orientation=Vertical).min_size[0]";
    const DIAMETER: &str = "slider.thumb(NONE).min_size[0]";
    const SPINNER: &str = "spinner.diameter";
    const SPINNER_MIN: &str = "spinner.min_diameter";
    const DIVIDER: &str = "splitter.divider_width";
    const BAR_HEIGHT: &str = "toolbar.bar(NONE).min_size[1]";
    const ARROW: &str = "expander.arrow(NONE).size";
    const ARROW_AREA: &str = "combo_box.arrow_area_width";
    const SCROLLBAR_CORNERS: &str = "scrollbar.thumb(NONE).corners";
    const RAIL_CORNERS: &str = "slider.track(NONE).corners";

    /// kde-breeze light on the 0.8.0 model.
    fn theme() -> ResolvedTheme {
        Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light())
    }

    /// Each formula's reads of `theme()`, as `mapping::build` hands them to `apply_base` and
    /// `apply_role`.
    fn cells() -> CellSource {
        cell_source(&theme(), &mut Vec::new())
    }

    fn base() -> BaseSource {
        base_source(&theme(), &mut Vec::new())
    }

    fn start() -> egui::Style {
        egui::Theme::Light.default_style()
    }

    /// egui's own treatment of a state the theme leaves unstated (0.8.0 spec §10, rule 0).
    fn rule_0(own: &egui::Style) -> Unstated<'_> {
        Unstated::Egui(&own.visuals.widgets)
    }

    fn build(r: &ResolvedTheme) -> Result<(SchemeStyles, Vec<Note>), Unmapped> {
        let prefs = AccessibilityPreferences::default();
        let input = SchemeInput {
            scheme: egui::Theme::Light,
            prefs: &prefs,
            row_height: None,
            defs: None,
            families: None,
            patch: None,
        };
        let mut notes = Vec::new();
        let src = sources(r, r, &mut notes)?;
        let s = compile_from(&input, &src, &mut notes);
        Ok((s, notes))
    }

    fn sanitised(notes: &[Note], path: &str) -> usize {
        notes
            .iter()
            .filter(|n| matches!(n, Note::ValueSanitised { path: p, .. } if *p == path))
            .count()
    }

    fn entries(w: &egui::style::Widgets) -> [egui::style::WidgetVisuals; 5] {
        [w.noninteractive, w.inactive, w.hovered, w.active, w.open]
    }

    // ---- D1, §6.5 -------------------------------------------------------------------------

    /// A solid scrollbar: the layout reserves the groove, the painted bar is the thumb, centred.
    #[test]
    fn d1_a_solid_groove_reserves_the_groove_and_paints_the_thumb() -> TestResult {
        let src = base();
        let groove = src
            .groove_width
            .ok_or("kde-breeze states its groove width")?;
        let thumb = src.thumb_width.ok_or("kde-breeze states its thumb width")?;
        let (g, th) = (groove.0, thumb.0);
        assert!(g > th, "kde-breeze states 21 / 8");
        let mut s = start();
        let mut notes = Vec::new();
        scrollbar_widths(&mut s, groove, thumb, None, &mut notes);
        let sc = &s.spacing.scroll;
        assert!(!sc.floating);
        assert_eq!(sc.bar_width, clamp_length(th));
        assert_eq!(
            sc.bar_inner_margin,
            (clamp_length(g) - clamp_length(th)) * 0.5
        );
        assert_eq!(sc.bar_outer_margin, sc.bar_inner_margin);
        assert_eq!(sc.allocated_width(), clamp_length(g)); // `egui/src/style.rs:656-662`
        assert!(notes.is_empty());
        Ok(())
    }

    #[test]
    fn d1_a_thumb_wider_than_the_groove_clamps_and_a_zero_groove_paints_nothing() {
        let mut s = start();
        scrollbar_widths(&mut s, (4.0, GROOVE), (9.0, THUMB), None, &mut Vec::new());
        assert_eq!(s.spacing.scroll.bar_width, 4.0);
        assert_eq!(s.spacing.scroll.bar_inner_margin, 0.0);
        assert_eq!(s.spacing.scroll.bar_outer_margin, 0.0);

        let mut s = start();
        scrollbar_widths(&mut s, (0.0, GROOVE), (9.0, THUMB), None, &mut Vec::new());
        assert_eq!(s.spacing.scroll.bar_width, 0.0);
        assert_eq!(s.spacing.scroll.allocated_width(), 0.0);

        let mut s = start();
        scrollbar_widths(&mut s, (-3.0, GROOVE), (9.0, THUMB), None, &mut Vec::new());
        assert_eq!(s.spacing.scroll.allocated_width(), 0.0);
    }

    /// An overlay bar takes no room, and its thumb goes from its width at rest to the one under
    /// the pointer, in the middle of the groove there: of 3 in 11 and 8 in 24 (adwaita's,
    /// gnome-rows.md GN-84.19), 3 to 8 wide, 8 from the edge.
    #[test]
    fn d1_the_overlay_branch_reserves_nothing_and_keeps_egui_s_opacities() {
        let mut s = start();
        let widened = [(24.0, WIDE_GROOVE), (8.0, WIDE_THUMB)];
        let (groove, thumb) = ((11.0, GROOVE), (3.0, THUMB));
        scrollbar_widths(&mut s, groove, thumb, Some(widened), &mut Vec::new());
        let sc = &s.spacing.scroll;
        let own = start().spacing.scroll;
        assert!(sc.floating);
        assert_eq!(sc.floating_allocated_width, 0.0);
        assert_eq!(sc.allocated_width(), 0.0);
        assert_eq!((sc.floating_width, sc.bar_width), (3.0, 8.0));
        assert_eq!((sc.bar_inner_margin, sc.bar_outer_margin), (8.0, 8.0));
        assert_eq!(
            sc.dormant_background_opacity,
            own.dormant_background_opacity
        );
        assert_eq!(sc.dormant_handle_opacity, own.dormant_handle_opacity);
        assert_eq!(sc.active_handle_opacity, own.active_handle_opacity);
        assert_eq!(sc.interact_handle_opacity, own.interact_handle_opacity);
    }

    /// A stated margin is egui's outer one, no more than the room beside the thumb, and the rest of
    /// that room its inner one; one that is not finite is noted and leaves the thumb in the middle.
    /// Without the code both margins are 6.5.
    #[test]
    fn d1_a_stated_margin_is_the_outer_one() {
        for (margin, want, noted) in [
            (3.0, (10.0, 3.0), 0),
            (-1.0, (13.0, 0.0), 0),
            (40.0, (0.0, 13.0), 0),
            (f32::NAN, (6.5, 6.5), 1),
        ] {
            let mut s = start();
            let mut notes = Vec::new();
            assert!(scrollbar_widths(
                &mut s,
                (21.0, GROOVE),
                (8.0, THUMB),
                None,
                &mut notes
            ));
            scrollbar_margin(&mut s, (margin, THUMB), &mut notes);
            let sc = &s.spacing.scroll;
            assert_eq!((sc.bar_inner_margin, sc.bar_outer_margin), want, "{margin}");
            assert_eq!(sanitised(&notes, THUMB), noted, "{margin}");
        }
    }

    /// Every bundled preset whose bar lies over the content has its thumb's two widths in the
    /// style, and no preset's bar beside the content is another for what it states under the
    /// pointer.
    #[test]
    fn d1_an_overlay_bars_thumb_is_as_wide_as_stated_at_rest_and_under_the_pointer() -> TestResult {
        let mut widening = Vec::new();
        for &preset in Preset::ALL {
            let r = Theme::preset(preset).resolve(&ThemeContext::light());
            let src = base_source(&r, &mut Vec::new());
            let (rest, _) = src.thumb_width.ok_or("a preset states its thumb width")?;
            let [_, (wide, _)] = src.widened_bar.ok_or("and the one under the pointer")?;
            let mut s = start();
            apply_base(&mut s, &src, &mut Vec::new());
            let scroll = s.spacing.scroll;
            if r.scrollbar.overlay_mode {
                assert_eq!(
                    (scroll.floating_width, scroll.bar_width),
                    (rest, wide),
                    "{preset:?}"
                );
                if wide > rest {
                    widening.push(preset);
                }
            } else {
                assert_eq!(scroll.bar_width, rest, "{preset:?}");
            }
        }
        assert!(widening.contains(&Preset::Adwaita) && widening.contains(&Preset::Windows11));
        Ok(())
    }

    /// A non-finite width leaves the whole `ScrollStyle` as the starting style has it and
    /// names the non-finite home, and only that one.
    #[test]
    fn d1_a_non_finite_width_writes_nothing_and_names_the_leaf() {
        let mut s = start();
        let mut notes = Vec::new();
        scrollbar_widths(&mut s, (f32::NAN, GROOVE), (8.0, THUMB), None, &mut notes);
        assert_eq!(s.spacing.scroll, start().spacing.scroll);
        assert_eq!(sanitised(&notes, GROOVE), 1);
        assert_eq!(sanitised(&notes, THUMB), 0);

        let mut s = start();
        let mut notes = Vec::new();
        scrollbar_widths(
            &mut s,
            (21.0, GROOVE),
            (f32::INFINITY, THUMB),
            None,
            &mut notes,
        );
        assert_eq!(s.spacing.scroll, start().spacing.scroll);
        assert_eq!(sanitised(&notes, THUMB), 1);
        assert_eq!(sanitised(&notes, GROOVE), 0);
    }

    // ---- D2, §6.6 -------------------------------------------------------------------------

    /// Where the Body row does not bite, `thickness = 1.25 · d` and `e = −w`, `w` each state's
    /// own outline width: the painted knob, outline included, is `d` across in every state,
    /// egui's own wider outline under the pointer and on a press (0.8.0 spec §10, rule 0)
    /// among them.
    #[test]
    fn d2_the_knob_is_the_diameter_where_the_row_does_not_bite() {
        let mut s = start();
        let w = &s.visuals.widgets;
        assert_ne!(w.inactive.fg_stroke.width, w.hovered.fg_stroke.width);
        assert_ne!(w.inactive.fg_stroke.width, w.active.fg_stroke.width);
        let mut notes = Vec::new();
        slider_geometry(&mut s, (20.0, DIAMETER), Some(15.0), &mut notes);
        assert_eq!(s.spacing.interact_size.y, 25.0);
        for e in entries(&s.visuals.widgets) {
            assert_eq!(e.expansion, -e.fg_stroke.width);
        }
        assert!(notes.is_empty());
    }

    /// A Body row taller than `1.25 · d` — a text-scaling factor above `1.0` — shrinks the disc
    /// back so the knob stays `d`: `handle_r + e + w == d / 2`.
    #[test]
    fn d2_a_taller_body_row_shrinks_the_disc_back_to_the_diameter() {
        let d = 20.0_f32;
        let mut s = start();
        let w = s.visuals.widgets.inactive.fg_stroke.width;
        let h = 30.0_f32;
        slider_geometry(&mut s, (d, DIAMETER), Some(h), &mut Vec::new());
        let thickness = h.max(s.spacing.interact_size.y);
        let e = s.visuals.widgets.inactive.expansion;
        assert_eq!(e, ((d - 0.8 * thickness) * 0.5).min(0.0) - w);
        assert!(e < -w, "the first term is negative here");
        let handle_r = thickness / 2.5; // `egui/src/widgets/slider.rs:885`
        assert!((handle_r + e + w - d * 0.5).abs() < 1e-4);
    }

    #[test]
    fn d2_no_row_height_a_zero_diameter_and_a_non_finite_one() {
        let mut s = start();
        let w = s.visuals.widgets.hovered.fg_stroke.width;
        slider_geometry(&mut s, (20.0, DIAMETER), None, &mut Vec::new());
        assert_eq!(
            s.visuals.widgets.hovered.expansion, -w,
            "no row height: the exact value where the floor does not bite"
        );

        let mut s = start();
        let h = 16.0_f32;
        slider_geometry(&mut s, (0.0, DIAMETER), Some(h), &mut Vec::new());
        assert_eq!(s.spacing.interact_size.y, 0.0);
        assert_eq!(
            s.visuals.widgets.hovered.expansion,
            ((0.0 - 0.8 * h.max(0.0)) * 0.5).min(0.0) - w
        );

        let mut s = start();
        slider_geometry(&mut s, (-7.0, DIAMETER), None, &mut Vec::new());
        assert_eq!(
            s.spacing.interact_size.y, 0.0,
            "a negative diameter is floored"
        );

        let mut s = start();
        let mut notes = Vec::new();
        slider_geometry(&mut s, (f32::NAN, DIAMETER), Some(h), &mut notes);
        assert_eq!(
            s.spacing.interact_size.y,
            start().spacing.interact_size.y,
            "egui's own value"
        );
        assert_eq!(s.visuals.widgets.hovered.expansion, -w);
        assert_eq!(sanitised(&notes, DIAMETER), 1);
    }

    // ---- D3, §6.7 -------------------------------------------------------------------------

    /// The spinner of `theme()` with its two sizes replaced.
    fn spinner(diameter: f32, min: f32) -> SpinnerCell {
        SpinnerCell {
            diameter: Some((diameter, SPINNER)),
            min_diameter: Some((min, SPINNER_MIN)),
            ..cells().spinner
        }
    }

    #[test]
    fn d3_the_spinner_takes_the_larger_of_diameter_and_minimum() {
        let mut s = start();
        let mut notes = Vec::new();
        spinner_size(&mut s, &spinner(16.0, 24.0), &mut notes);
        assert_eq!(s.spacing.interact_size.y, 24.0);
        assert!(notes.is_empty());

        let mut s = start();
        spinner_size(&mut s, &spinner(16.0, -1.0), &mut Vec::new());
        assert_eq!(s.spacing.interact_size.y, 16.0);

        let mut s = start();
        spinner_size(&mut s, &spinner(-5.0, -1.0), &mut Vec::new());
        assert_eq!(s.spacing.interact_size.y, 0.0, "a negative size is floored");
    }

    /// Each operand passes `finite_or` before the `max`: a `NaN` is reported, never silently
    /// dropped by `f32::max`.
    #[test]
    fn d3_a_non_finite_operand_takes_egui_s_value_and_is_reported() {
        let mut s = start();
        let mut notes = Vec::new();
        spinner_size(&mut s, &spinner(f32::INFINITY, 0.0), &mut notes);
        assert_eq!(s.spacing.interact_size.y, start().spacing.interact_size.y);
        assert_eq!(sanitised(&notes, SPINNER), 1);

        let mut s = start();
        let mut notes = Vec::new();
        spinner_size(&mut s, &spinner(16.0, f32::NAN), &mut notes);
        assert_eq!(s.spacing.interact_size.y, 16.0, "no floor");
        assert_eq!(sanitised(&notes, SPINNER_MIN), 1);
    }

    // ---- D4, §6.8 -------------------------------------------------------------------------

    #[test]
    fn d4_the_scrollbar_radii_are_the_defaults_radius_and_the_rail_is_capped_at_half_its_height() {
        let mut s = start();
        let mut notes = Vec::new();
        scrollbar_radii(&mut s, (3.0, SCROLLBAR_CORNERS), &mut notes);
        assert!(notes.is_empty());
        let w = &s.visuals.widgets;
        assert_eq!(w.inactive.corner_radius, egui::CornerRadius::same(3));
        assert_eq!(w.hovered.corner_radius, egui::CornerRadius::same(3));
        assert_eq!(w.active.corner_radius, egui::CornerRadius::same(3));
        assert_eq!(
            w.noninteractive.corner_radius,
            start().visuals.widgets.noninteractive.corner_radius
        );

        let mut s = start();
        let mut notes = Vec::new();
        s.spacing.slider_rail_height = 8.0;
        slider_rail_radius(&mut s, (10.0, RAIL_CORNERS), &mut notes);
        assert_eq!(
            s.visuals.widgets.inactive.corner_radius,
            egui::CornerRadius::same(4)
        );
        slider_rail_radius(&mut s, (3.0, RAIL_CORNERS), &mut notes);
        assert_eq!(
            s.visuals.widgets.inactive.corner_radius,
            egui::CornerRadius::same(3)
        );
        slider_rail_radius(&mut s, (-2.0, RAIL_CORNERS), &mut notes);
        assert_eq!(
            s.visuals.widgets.inactive.corner_radius,
            egui::CornerRadius::same(0)
        );
        assert!(notes.is_empty());

        // A non-finite radius keeps each sink's own value, reported at its home.
        let mut s = start();
        let mut notes = Vec::new();
        scrollbar_radii(&mut s, (f32::NAN, SCROLLBAR_CORNERS), &mut notes);
        slider_rail_radius(&mut s, (f32::NAN, RAIL_CORNERS), &mut notes);
        assert_eq!(s.visuals.widgets, start().visuals.widgets);
        assert_eq!(sanitised(&notes, SCROLLBAR_CORNERS), 1);
        assert_eq!(sanitised(&notes, RAIL_CORNERS), 1);
        assert_eq!(notes.len(), 2);
    }

    /// A non-finite radius of the scroll bar thumb's corners is reported at its home once, and
    /// the trough's and the thumb's entries keep the radius the cell inherits from the base style.
    /// No patch states one (native-theme drops a non-finite patch value), so the read is changed
    /// in the sources the atlas compiles.
    #[test]
    fn d4_a_non_finite_scrollbar_radius_is_reported_and_the_base_s_stands() -> TestResult {
        let r = theme();
        assert!(
            cells().scrollbar.radius.is_some(),
            "kde-breeze states the thumb's corners"
        );
        let prefs = AccessibilityPreferences::default();
        let input = SchemeInput {
            scheme: egui::Theme::Light,
            prefs: &prefs,
            row_height: None,
            defs: None,
            families: None,
            patch: None,
        };
        for v in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut notes = Vec::new();
            let mut src = sources(&r, &r, &mut notes)?;
            assert!(
                crate::known_notes::unknown(Preset::KdeBreeze, &notes).is_empty(),
                "{notes:?}"
            );
            src.cells.scrollbar.radius = Some((v, SCROLLBAR_CORNERS));
            let s = compile_from(&input, &src, &mut notes);
            assert_eq!(sanitised(&notes, SCROLLBAR_CORNERS), 1, "{v}");
            let base = &s.base.visuals.widgets;
            let cell = &s.cell(Role::Scrollbar, RoleVariant::Normal).visuals.widgets;
            assert_eq!(
                [cell.inactive, cell.hovered, cell.active].map(|e| e.corner_radius),
                [base.inactive, base.hovered, base.active].map(|e| e.corner_radius),
                "{v}"
            );
        }
        Ok(())
    }

    // ---- D5, D6, D7, §6.9 ------------------------------------------------------------------

    /// The scroll bar's pressed thumb is written where the theme states it, and an unstated one
    /// keeps egui's own; the slider knob's hovered and pressed fills, unstated, take egui's own
    /// treatment (0.8.0 spec §10, rule 0), stated, the state's own.
    #[test]
    fn d5_d6_the_pressed_thumb_and_the_hovered_handle_fall_back_by_rule_0() {
        let own = start();
        let ow = &own.visuals.widgets;
        let c = Rgba {
            r: 9,
            g: 8,
            b: 7,
            a: 255,
        };
        let mut src = base();
        src.thumb[2] = None;
        let mut s = start();
        apply_base(&mut s, &src, &mut Vec::new());
        assert_eq!(s.visuals.widgets.active.bg_fill, ow.active.bg_fill);
        src.thumb[2] = Some((c, "scrollbar.thumb(PRESSED).fill"));
        apply_base(&mut s, &src, &mut Vec::new());
        assert_eq!(s.visuals.widgets.active.bg_fill, to_color32(c));

        // egui's own where its entry differs from its resting one, else the knob's rest
        let rest = cells().slider.thumb[0];
        let rest_fill = rest.map_or(ow.hovered.bg_fill, |(c, _)| to_color32(c));
        let by_rule_0 = |e: &egui::style::WidgetVisuals| {
            if e.bg_fill == ow.inactive.bg_fill {
                rest_fill
            } else {
                e.bg_fill
            }
        };
        let mut s = start();
        slider_thumb_colours(&mut s, [rest, None, None], rule_0(&own), &mut Vec::new());
        assert_eq!(s.visuals.widgets.hovered.bg_fill, by_rule_0(&ow.hovered));
        assert_eq!(s.visuals.widgets.active.bg_fill, by_rule_0(&ow.active));
        let hover = Some((c, "slider.thumb(HOVER).fill"));
        slider_thumb_colours(&mut s, [rest, hover, None], rule_0(&own), &mut Vec::new());
        assert_eq!(s.visuals.widgets.hovered.bg_fill, to_color32(c));
        assert_eq!(s.visuals.widgets.active.bg_fill, by_rule_0(&ow.active));
        let press = Some((c, "slider.thumb(PRESSED).fill"));
        slider_thumb_colours(&mut s, [rest, None, press], rule_0(&own), &mut Vec::new());
        assert_eq!(s.visuals.widgets.active.bg_fill, to_color32(c));

        // §6.4: a colour with alpha 0 reaching a `bg_fill` is written and reported once.
        let clear = Rgba {
            r: 0,
            g: 0,
            b: 0,
            a: 0,
        };
        let mut notes = Vec::new();
        let hover = Some((clear, "slider.thumb(HOVER).fill"));
        slider_thumb_colours(&mut s, [rest, hover, None], rule_0(&own), &mut notes);
        assert_eq!(s.visuals.widgets.hovered.bg_fill.a(), 0);
        assert_eq!(notes.iter().filter(|n| matches!(n, Note::TransparentFill { path, .. } if *path == "slider.thumb(HOVER).fill")).count(), 1);
    }

    /// The splitter of `theme()` with its width replaced.
    fn splitter(width: f32) -> SplitterCell {
        SplitterCell {
            width: Some((width, DIVIDER)),
            ..cells().splitter
        }
    }

    #[test]
    fn d7_the_splitter_writes_three_strokes_of_one_width() {
        let own = start();
        let ow = &own.visuals.widgets;
        let sp = splitter(6.0);
        let color = sp
            .color
            .map_or(ow.noninteractive.bg_stroke.color, to_color32);
        let hover = sp.hover.map_or(ow.hovered.fg_stroke.color, to_color32);
        // a drag the theme states nothing for is egui's own pressed line (rule 0)
        let drag = sp.pressed.map_or(ow.active.fg_stroke.color, to_color32);
        let mut s = start();
        let mut notes = Vec::new();
        splitter_strokes(&mut s, &sp, rule_0(&own), &mut notes);
        let w = &s.visuals.widgets;
        assert_eq!(w.noninteractive.bg_stroke, egui::Stroke::new(6.0, color));
        assert_eq!(w.hovered.fg_stroke, egui::Stroke::new(6.0, hover));
        assert_eq!(w.active.fg_stroke, egui::Stroke::new(6.0, drag));
        assert!(notes.is_empty());

        let mut s = start();
        splitter_strokes(&mut s, &splitter(0.0), rule_0(&own), &mut Vec::new());
        assert_eq!(
            s.visuals.widgets.noninteractive.bg_stroke.width, 0.0,
            "an invisible divider"
        );

        // A non-finite width keeps each stroke's own width, the colours are still written.
        let mut s = start();
        let mut notes = Vec::new();
        splitter_strokes(
            &mut s,
            &splitter(f32::NEG_INFINITY),
            rule_0(&own),
            &mut notes,
        );
        let w = &s.visuals.widgets;
        assert_eq!(
            w.noninteractive.bg_stroke.width,
            ow.noninteractive.bg_stroke.width
        );
        assert_eq!(w.noninteractive.bg_stroke.color, color);
        assert_eq!(w.hovered.fg_stroke.width, ow.hovered.fg_stroke.width);
        assert_eq!(w.hovered.fg_stroke.color, hover);
        assert_eq!(sanitised(&notes, DIVIDER), 1);
    }

    // ---- R-BAR, §6.10 ----------------------------------------------------------------------

    /// The toolbar of `theme()` with its bar height replaced, under a panel that shows its
    /// separator line.
    fn toolbar(bar_height: Read<f32>) -> ToolbarCell {
        ToolbarCell {
            bar_height,
            panel_line: true,
            ..cells().toolbar
        }
    }

    #[test]
    fn r_bar_subtracts_the_frame_and_the_separator_room_from_the_stated_height() {
        let mut s = start();
        s.visuals.widgets.noninteractive.bg_stroke.width = 1.0; // the Toolbar cell's `toolbar.bar(NONE).stroke.width`
        let own = s.spacing.interact_size.y;

        toolbar_bar_height(&mut s, &toolbar(None), &mut Vec::new());
        assert_eq!(
            s.spacing.interact_size.y, own,
            "no stated height: egui's own sizing stands"
        );

        let tb = toolbar(Some((40.0, BAR_HEIGHT)));
        toolbar_bar_height(&mut s, &tb, &mut Vec::new());
        let frame = egui::Frame::side_top_panel(&s);
        let inner = to_margin(frame.inner_margin, tb.padding.values);
        let total_v = f32::from(inner.top)
            + f32::from(inner.bottom)
            + 2.0 * frame.stroke.width
            + f32::from(frame.outer_margin.top)
            + f32::from(frame.outer_margin.bottom)
            + 1.0;
        assert_eq!(s.spacing.interact_size.y, clamp_length(40.0 - total_v));

        toolbar_bar_height(&mut s, &toolbar(Some((0.0, BAR_HEIGHT))), &mut Vec::new());
        assert_eq!(
            s.spacing.interact_size.y, 0.0,
            "a stated zero, and a height below the frame, floor at 0"
        );

        toolbar_bar_height(&mut s, &toolbar(Some((-4.0, BAR_HEIGHT))), &mut Vec::new());
        assert_eq!(s.spacing.interact_size.y, 0.0);

        let mut s = start();
        let mut notes = Vec::new();
        toolbar_bar_height(&mut s, &toolbar(Some((f32::NAN, BAR_HEIGHT))), &mut notes);
        assert_eq!(s.spacing.interact_size.y, own);
        assert_eq!(sanitised(&notes, BAR_HEIGHT), 1);
    }

    // ---- R-ARROW and the checkbox inset, §6.11 ---------------------------------------------

    #[test]
    fn r_arrow_inverts_egui_s_triangle_scaling() {
        let mut s = start();
        expander_arrow_size(&mut s, Some((12.0, ARROW)), &mut Vec::new());
        assert_eq!(s.spacing.icon_width_inner, clamp_length(12.0 * (4.0 / 3.0)));

        expander_arrow_size(&mut s, Some((-3.0, ARROW)), &mut Vec::new());
        assert_eq!(s.spacing.icon_width_inner, 0.0);

        expander_arrow_size(&mut s, Some((f32::MAX, ARROW)), &mut Vec::new());
        assert!(
            s.spacing.icon_width_inner.is_finite(),
            "the product's overflow is capped"
        );

        let mut s = start();
        let mut notes = Vec::new();
        expander_arrow_size(&mut s, Some((f32::NAN, ARROW)), &mut notes);
        assert_eq!(s.spacing.icon_width_inner, start().spacing.icon_width_inner);
        assert_eq!(sanitised(&notes, ARROW), 1);
    }

    #[test]
    fn the_checkbox_inset_is_the_box_less_the_mean_of_both_pairs() -> TestResult {
        let MarkRoom::Padding(Sides { paths, .. }) = cells().checkbox.mark_room else {
            return Err("the check box's mark is sized by its padding".into());
        };
        let [_, right_path, _, left_path] = paths;
        let set = |l: Option<f32>, r: Option<f32>, top: Option<f32>, b: Option<f32>| Sides {
            values: [top, r, b, l],
            paths,
        };
        let mut s = start();
        s.spacing.icon_width = 20.0; // the cell's `checkbox.indicator(NONE).min_size[0]` after its rule (§5.3)

        let p = set(Some(3.0), Some(3.0), Some(3.0), Some(3.0));
        checkbox_mark_inset(&mut s, &p, &mut Vec::new());
        assert_eq!(
            s.spacing.icon_width_inner, 14.0,
            "adwaita's 3/3/3/3 in a 20 box"
        );

        let p = set(Some(3.0), Some(3.0), Some(5.0), Some(5.0));
        checkbox_mark_inset(&mut s, &p, &mut Vec::new());
        assert_eq!(s.spacing.icon_width_inner, 12.0, "the mean of both pairs");

        let p = set(Some(30.0), Some(30.0), Some(30.0), Some(30.0));
        checkbox_mark_inset(&mut s, &p, &mut Vec::new());
        assert_eq!(
            s.spacing.icon_width_inner, 0.0,
            "an inset larger than the box is floored"
        );

        let mut s = start();
        let p = set(Some(3.0), None, Some(3.0), Some(3.0));
        let mut notes = Vec::new();
        checkbox_mark_inset(&mut s, &p, &mut notes);
        assert_eq!(
            s.spacing.icon_width_inner,
            start().spacing.icon_width_inner,
            "a side unstated: egui's own"
        );
        assert!(notes.is_empty());

        let p = set(Some(3.0), Some(f32::INFINITY), Some(3.0), Some(3.0));
        checkbox_mark_inset(&mut s, &p, &mut notes);
        assert_eq!(s.spacing.icon_width_inner, start().spacing.icon_width_inner);
        assert_eq!(sanitised(&notes, right_path), 1);
        assert_eq!(sanitised(&notes, left_path), 0);
        Ok(())
    }

    /// The radio's dot is drawn as wide as stated, and its circle keeps its outer edge whatever
    /// its outline's width; a dot of no finite size is egui's, reported.
    #[test]
    fn the_dot_is_its_stated_width_and_the_circle_holds_its_edge() {
        const DOT: &str = "radio.dot(NONE).min_size[0]";
        let mut s = start();
        mark_size(&mut s, &MarkRoom::Dot(Some((8.0, DOT))), &mut Vec::new());
        assert_eq!(s.spacing.icon_width_inner / EGUI_DOT_DIVISOR, 4.0);
        let mut s = start();
        let mut notes = Vec::new();
        mark_size(&mut s, &MarkRoom::Dot(Some((f32::NAN, DOT))), &mut notes);
        mark_size(&mut s, &MarkRoom::Dot(None), &mut notes);
        assert_eq!(s.spacing.icon_width_inner, start().spacing.icon_width_inner);
        assert_eq!(sanitised(&notes, DOT), 1);

        let w = &mut s.visuals.widgets;
        w.inactive.bg_stroke.width = 2.0;
        w.hovered.bg_stroke.width = 3.0;
        hold_circle(w, [0.0; 5]);
        assert_eq!((w.inactive.expansion, w.hovered.expansion), (-2.0, -3.0));
        let before = line_widths(w);
        w.inactive.bg_stroke.width = 5.0;
        hold_circle(w, before);
        assert_eq!((w.inactive.expansion, w.hovered.expansion), (-5.0, -3.0));
    }

    // ---- the combo-box arrow area, §6.12 -----------------------------------------------------

    #[test]
    fn the_arrow_area_reserves_the_stated_width_beside_the_icon() {
        let mut s = start();
        s.spacing.icon_width = 12.0; // the cell's `combo_box.chevron(NONE).size` after its rule (§5.4)
        let own = s.spacing.icon_spacing;

        combo_box_arrow_area(&mut s, None, &mut Vec::new());
        assert_eq!(s.spacing.icon_spacing, own);

        combo_box_arrow_area(&mut s, Some((38.0, ARROW_AREA)), &mut Vec::new());
        assert_eq!(s.spacing.icon_spacing, 26.0);
        assert_eq!(s.spacing.icon_spacing + s.spacing.icon_width, 38.0);

        combo_box_arrow_area(&mut s, Some((5.0, ARROW_AREA)), &mut Vec::new());
        assert_eq!(s.spacing.icon_spacing, 0.0, "never a negative gap");

        let mut s = start();
        let mut notes = Vec::new();
        combo_box_arrow_area(&mut s, Some((f32::NAN, ARROW_AREA)), &mut notes);
        assert_eq!(s.spacing.icon_spacing, own);
        assert_eq!(sanitised(&notes, ARROW_AREA), 1);
    }

    // ---- §6.13 and §6.14 ------------------------------------------------------------------

    /// `layout.border_opacity` (0.7.2's `defaults.border.opacity`) is the text colour's share
    /// already folded into every stated border colour (docs/platform-facts.md §2.1.6), so the
    /// connector multiplies no colour by it: every style of the scheme, the base, each role
    /// cell of each variant and each surface's stroke, is what it is at the preset's own
    /// opacity, whatever the opacity, and a non-finite one is never read.
    #[test]
    fn no_border_colour_carries_the_border_opacity() -> TestResult {
        let (want, _) = build(&theme())?;
        for opacity in [0.0, 0.5, 1.0, f32::NAN] {
            let mut r = theme();
            r.layout.border_opacity = opacity;
            let (s, notes) = build(&r)?;
            assert_eq!(s.base.visuals, want.base.visuals, "{opacity}");
            for role in Role::all() {
                for variant in RoleVariant::all() {
                    assert_eq!(
                        s.cell(*role, *variant).visuals,
                        want.cell(*role, *variant).visuals,
                        "{opacity}: {role:?} {variant:?}"
                    );
                }
            }
            for surface in Surface::all() {
                assert_eq!(
                    s.frame(*surface).stroke,
                    want.frame(*surface).stroke,
                    "{opacity}: {surface:?}"
                );
            }
            assert_eq!(sanitised(&notes, "layout.border_opacity"), 0, "{opacity}");
        }
        Ok(())
    }

    /// `apply_base`'s gate: a window or popup the theme draws without a shadow has none; one
    /// with a shadow keeps egui's geometry and takes the theme's colour, where the theme states
    /// no drop shadow of its own.
    #[test]
    fn the_shadow_gate_replaces_only_the_colour() -> TestResult {
        let own = start().visuals;
        let mut src = base();
        let shadow = src.shadow.ok_or("kde-breeze states its shadow colour")?;
        src.window_drop = None;
        src.popup_drop = None;
        src.window_shadow = true;
        src.popup_shadow = false;
        let s = base_style_from(egui::Theme::Light, None, &src, &mut Vec::new());
        assert_eq!(
            s.visuals.window_shadow,
            to_shadow(own.window_shadow, shadow, true)
        );
        assert_eq!(s.visuals.window_shadow.blur, own.window_shadow.blur);
        assert_eq!(s.visuals.window_shadow.offset, own.window_shadow.offset);
        assert_eq!(s.visuals.popup_shadow, egui::Shadow::NONE);

        src.window_shadow = false;
        src.popup_shadow = true;
        let s = base_style_from(egui::Theme::Light, None, &src, &mut Vec::new());
        assert_eq!(s.visuals.window_shadow, egui::Shadow::NONE);
        assert_eq!(
            s.visuals.popup_shadow,
            to_shadow(own.popup_shadow, shadow, true)
        );
        Ok(())
    }
}
