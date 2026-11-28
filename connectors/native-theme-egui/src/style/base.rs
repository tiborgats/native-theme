//! The base `Style` of one colour scheme (§3.4): §5.1's DIRECT rows, §5.9's base owners, the
//! five `text_styles` sizes (§8.5), `layout.widget_gap` (§6.16), the line spacing (§6.15) and
//! the tooltip delay.
//! The five `WidgetVisuals` entries are `states::write_states`'s.

use egui::TextStyle;

use native_theme::theme::ResolvedPadding;

#[cfg(test)]
use super::BuildInput;
use super::line::LineAlign;
use super::states::{
    BorderEntries, BorderSource, Edge, FillField, FillSource, Layer, OpenFrom, StateLine,
    StateSource, TextSource, Unstated, state_borders, write_states_with,
};
use super::{push_note, saturates_i8};
use crate::accessors::scaled_text_size;
use crate::convert::{
    Rgba, button_padding_outside, clamp_length, finite_or, i8_from_f32_saturating,
    padding_with_line, to_color32, to_corner_radius, to_margin, u8_from_f32_saturating,
    unit_interval,
};
use crate::{AccessibilityPreferences, LayoutTheme, Note, ResolvedTheme};

/// A length sink: the non-finite rule with egui's own value, reported, then `clamp_length`
/// (§7.2). A finite value merely clamped reports nothing.
pub(crate) fn length(path: &'static str, v: f32, own: f32, notes: &mut Vec<Note>) -> f32 {
    if !v.is_finite() {
        push_note(notes, Note::ValueSanitised { path });
    }
    clamp_length(finite_or(v, own))
}

/// A corner radius: `to_corner_radius` over the sink's own, reported when non-finite.
pub(crate) fn radius(
    path: &'static str,
    own: egui::CornerRadius,
    v: f32,
    notes: &mut Vec<Note>,
) -> egui::CornerRadius {
    if !v.is_finite() {
        push_note(notes, Note::ValueSanitised { path });
    }
    to_corner_radius(own, v)
}

/// A border stroke: the colour as converted, the width over the sink's own (`to_stroke`'s
/// rule, §7.2), a non-finite one reported for `width_path`. Every border colour is the
/// final line colour: `defaults.border.opacity` is already folded into it, and no stroke
/// multiplies it again (native-theme/src/model/border.rs, `DefaultsBorderSpec::opacity`).
pub(crate) fn stroke(
    width_path: &'static str,
    own: egui::Stroke,
    color: egui::Color32,
    width: f32,
    notes: &mut Vec<Note>,
) -> egui::Stroke {
    if !width.is_finite() {
        push_note(notes, Note::ValueSanitised { path: width_path });
    }
    egui::Stroke::new(clamp_length(finite_or(width, own.width)), color)
}

/// An opacity sink (`disabled_alpha`): egui's own when non-finite, reported; else clamped
/// into `0.0..=1.0` (§7.2, §7.4).
pub(crate) fn opacity(path: &'static str, v: f32, own: f32, notes: &mut Vec<Note>) -> f32 {
    if v.is_finite() {
        unit_interval(v)
    } else {
        push_note(notes, Note::ValueSanitised { path });
        own
    }
}

/// A four-sided margin: `to_margin` over the sink's own, a non-finite side reported as
/// sanitised and a saturated one as saturated (§7.2's emission rule). `paths` are the four
/// side leaves in `to_margin`'s order: top, right, bottom, left, and `sides` their values,
/// each `None` where unstated.
pub(crate) fn margin_of(
    paths: [&'static str; 4],
    own: egui::Margin,
    sides: [Option<f32>; 4],
    notes: &mut Vec<Note>,
) -> egui::Margin {
    for (side, path) in sides.into_iter().zip(paths) {
        if let Some(v) = side {
            if !v.is_finite() {
                push_note(notes, Note::ValueSanitised { path });
            } else if saturates_i8(v) {
                push_note(notes, Note::ValueSaturated { path });
            }
        }
    }
    to_margin(own, sides)
}

/// `Spacing::button_padding` from a widget's padding (§5's pair rule, `to_button_padding`), four
/// sides given as top, right, bottom, left, each `None` where unstated, and the border's line
/// width, which a `None` leaves out of the sum; a non-finite side is reported. The line width
/// is reported where its stroke is written, not here (once per leaf).
pub(crate) fn button_padding_of(
    paths: [&'static str; 4],
    sides: [Option<f32>; 4],
    line_width: Option<f32>,
    own: egui::Vec2,
    notes: &mut Vec<Note>,
) -> egui::Vec2 {
    for (side, path) in sides.into_iter().zip(paths) {
        if side.is_some_and(|v| !v.is_finite()) {
            push_note(notes, Note::ValueSanitised { path });
        }
    }
    let outside = match line_width {
        Some(width) => padding_with_line(sides, width),
        None => padding_with_line(sides, 0.0),
    };
    button_padding_outside(own, outside)
}

/// §6.15: the theme's line box less epaint's row, floored at egui's `0.0`
/// (`egui/src/style.rs:1465`); `0.0` too with no row or a non-finite multiplier.
pub(crate) fn line_spacing(line_height: f32, size: f32, row_height: Option<f32>) -> f32 {
    match row_height {
        Some(row) if line_height.is_finite() => clamp_length(line_height * size - row),
        _ => 0.0,
    }
}

/// A value the mapping writes, where the theme states it, with the place a note names it by:
/// the 0.7.2 leaf, or the 0.8.0 home.
pub(crate) type Read<T> = Option<(T, &'static str)>;

/// Four sides, top, right, bottom, left, each `None` where unstated, with their places.
pub(crate) struct Sides {
    pub values: [Option<f32>; 4],
    pub paths: [&'static str; 4],
}

/// The button's states the base style's four interactive entries take (§6.1).
pub(crate) struct ButtonStates {
    /// The body's fill at rest, hovered and pressed.
    pub fill: [Read<Rgba>; 3],
    /// The label's colour at rest and hovered.
    pub label: [Option<Rgba>; 2],
    pub border: Edge,
    pub border_paths: [&'static str; 2],
    pub align: LineAlign,
    /// The hovered and the pressed or focused border (egui's `active` is both).
    pub state_border: [Option<StateLine>; 2],
}

impl ButtonStates {
    /// The 0.7.2 model's button, every value stated.
    pub(crate) fn old(t: &ResolvedTheme) -> Self {
        let b = &t.button;
        Self {
            fill: [
                Some((b.background_color, "button.background_color")),
                Some((b.hover_background, "button.hover_background")),
                Some((
                    b.active_background.unwrap_or(b.hover_background),
                    "button.active_background",
                )), // §6.4
            ],
            label: [Some(b.font.color), Some(b.hover_text_color)],
            border: Edge::old(&b.border),
            border_paths: ["button.border.corner_radius", "button.border.line_width"],
            align: LineAlign::Outside,
            // a theme that states both and they differ: a pressed button takes the focus border
            state_border: [
                StateLine::colour(Some(b.hover_border_color.unwrap_or(b.border.color))),
                StateLine::colour(Some(
                    b.focus_border_color
                        .or(b.hover_border_color)
                        .unwrap_or(b.border.color),
                )),
            ],
        }
    }
}

/// What the base style and [`crate::style::derived::apply_base`] read, from either model, each
/// value `None` where the theme states none, so that egui's own stays (spec §10, rule 0).
pub(crate) struct BaseSource {
    /// The five slots' sizes, scaled by the text scale: Small, Body, Monospace, Button, Heading.
    pub sizes: [Read<f32>; 5],
    pub window_fill: Read<Rgba>,
    pub text: Option<Rgba>,
    pub muted: Option<Rgba>,
    pub shadow: Option<Rgba>,
    pub link: Option<Rgba>,
    pub selection: Option<Rgba>,
    pub selection_text: Option<Rgba>,
    pub danger: Option<Rgba>,
    pub warning: Option<Rgba>,
    /// The border of frames and separators: the window's and `noninteractive`'s stroke.
    pub border: Edge,
    pub border_paths: [&'static str; 2],
    pub radius_lg: Read<f32>,
    pub disabled_opacity: Read<f32>,
    pub menu_fill: Option<Rgba>,
    pub overlay_scrollbar: bool,
    pub track: Option<Rgba>,
    pub input_fill: Option<Rgba>,
    pub alternate_row: Option<Rgba>,
    pub caret: Option<Rgba>,
    pub blink_on_ms: Option<u32>,
    pub blink_off_ms: Option<u32>,
    pub window_radius: Read<f32>,
    pub window_padding: Sides,
    pub min_height: Read<f32>,
    pub button_padding: Sides,
    pub indicator_width: Read<f32>,
    pub label_gap: Read<f32>,
    pub rail_height: Read<f32>,
    pub combo_width: Read<f32>,
    pub tooltip_width: Read<f32>,
    pub min_thumb: Read<f32>,
    pub widget_gap: Option<f32>,
    /// The tooltip's delay, in egui's seconds.
    pub tooltip_delay: Option<f32>,
    pub button: ButtonStates,
    /// The scroll bar's thumb at rest, hovered and pressed.
    pub thumb: [Read<Rgba>; 3],
    pub title_bar_fill: Option<Rgba>,
    pub line_height: Read<f32>,
    pub groove_width: Read<f32>,
    pub thumb_width: Read<f32>,
    pub window_shadow: bool,
    pub popup_shadow: bool,
    /// The window's and the popups' drop shadow where the theme states one; the 0.7.2 model
    /// states none, and egui's geometry stays.
    pub window_drop: Option<DropShadow>,
    pub popup_drop: Option<DropShadow>,
}

/// The one outset shadow egui draws (`epaint-0.37.0/src/shadow.rs`, `Shadow`: an offset, a blur
/// and a spread in whole points, and a colour) where the theme states a shadow: the primary
/// drop shadow layer, its first outset one (spec §10, rule 2), with the home a note names it by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DropShadow {
    pub offset: [f32; 2],
    pub blur: f32,
    pub spread: f32,
    pub color: Rgba,
    pub home: &'static str,
}

impl DropShadow {
    /// egui's `Shadow` of it: each length rounded into its field, a non-finite one `own`'s and
    /// one the field cannot hold saturated, each reported at the home (§7.2).
    pub(crate) fn shadow(&self, own: egui::Shadow, notes: &mut Vec<Note>) -> egui::Shadow {
        let path = self.home;
        let mut finite = |v: f32| {
            if !v.is_finite() {
                push_note(notes, Note::ValueSanitised { path });
            }
            v.is_finite().then_some(v)
        };
        let [x, y] = self.offset;
        let (x, y, blur, spread) = (finite(x), finite(y), finite(self.blur), finite(self.spread));
        let mut saturated = false;
        let mut offset = |v: Option<f32>, own: i8| {
            v.map_or(own, |v| {
                saturated |= saturates_i8(v);
                i8_from_f32_saturating(v)
            })
        };
        let offset = [offset(x, own.offset[0]), offset(y, own.offset[1])];
        let mut length = |v: Option<f32>, own: u8| {
            v.map_or(own, |v| {
                let got = u8_from_f32_saturating(v);
                saturated |= (f32::from(got) - v).abs() > 0.5;
                got
            })
        };
        let (blur, spread) = (length(blur, own.blur), length(spread, own.spread));
        if saturated {
            push_note(notes, Note::ValueSaturated { path });
        }
        egui::Shadow {
            offset,
            blur,
            spread,
            color: to_color32(self.color),
        }
    }
}

impl BaseSource {
    /// The 0.7.2 model's reads, every value stated, the text sizes scaled by `prefs`.
    pub(crate) fn old(
        t: &ResolvedTheme,
        prefs: &AccessibilityPreferences,
        layout: &LayoutTheme,
    ) -> Self {
        let d = &t.defaults;
        let b = &t.button;
        let sb = &t.scrollbar;
        let scaled = |size: f32, path| Some((scaled_text_size(size, prefs), path));
        let sides = |p: &ResolvedPadding, paths| Sides {
            values: [p.top, p.right, p.bottom, p.left],
            paths,
        };
        Self {
            sizes: [
                scaled(t.text_scale.caption.size, "text_scale.caption.size"),
                scaled(d.font.size, "defaults.font.size"),
                scaled(d.mono_font.size, "defaults.mono_font.size"),
                scaled(b.font.size, "button.font.size"),
                scaled(
                    t.text_scale.section_heading.size,
                    "text_scale.section_heading.size",
                ),
            ],
            window_fill: Some((d.background_color, "defaults.background_color")),
            text: Some(d.text_color),
            muted: Some(d.muted_color),
            shadow: Some(d.shadow_color),
            link: Some(d.link_color),
            selection: Some(d.selection_background),
            selection_text: Some(d.selection_text_color),
            danger: Some(d.danger_color),
            warning: Some(d.warning_color),
            border: Edge {
                color: Some(d.border.color),
                width: Some(d.border.line_width),
                radius: Some(d.border.corner_radius),
            },
            border_paths: [
                "defaults.border.corner_radius",
                "defaults.border.line_width",
            ],
            radius_lg: Some((
                d.border.corner_radius_lg,
                "defaults.border.corner_radius_lg",
            )),
            disabled_opacity: Some((d.disabled_opacity, "defaults.disabled_opacity")),
            menu_fill: Some(t.menu.background_color),
            overlay_scrollbar: sb.overlay_mode,
            track: Some(sb.track_color),
            input_fill: Some(t.input.background_color),
            alternate_row: Some(t.list.alternate_row_background),
            caret: Some(t.input.caret_color),
            blink_on_ms: t.input.caret_blink_on,
            blink_off_ms: t.input.caret_blink_off,
            window_radius: Some((t.window.border.corner_radius, "window.border.corner_radius")),
            window_padding: sides(
                &t.window.border.padding,
                [
                    "window.border.padding.top",
                    "window.border.padding.right",
                    "window.border.padding.bottom",
                    "window.border.padding.left",
                ],
            ),
            min_height: Some((b.min_height, "button.min_height")),
            button_padding: sides(
                &b.border.padding,
                [
                    "button.border.padding.top",
                    "button.border.padding.right",
                    "button.border.padding.bottom",
                    "button.border.padding.left",
                ],
            ),
            indicator_width: Some((t.checkbox.indicator_width, "checkbox.indicator_width")),
            label_gap: Some((t.checkbox.label_gap, "checkbox.label_gap")),
            rail_height: Some((t.slider.track_height, "slider.track_height")),
            combo_width: Some((t.combo_box.min_width, "combo_box.min_width")),
            tooltip_width: Some((t.tooltip.max_width, "tooltip.max_width")),
            min_thumb: Some((sb.min_thumb_length, "scrollbar.min_thumb_length")),
            widget_gap: layout.widget_gap,
            // the theme's milliseconds as egui's seconds (`egui/src/style.rs:928`)
            tooltip_delay: t.tooltip.show_delay.map(|ms| f32::from(ms) / 1000.0),
            button: ButtonStates::old(t),
            thumb: [
                Some((sb.thumb_color, "scrollbar.thumb_color")),
                Some((sb.thumb_hover_color, "scrollbar.thumb_hover_color")),
                Some(match sb.thumb_active_color {
                    Some(c) => (c, "scrollbar.thumb_active_color"),
                    None => (sb.thumb_hover_color, "scrollbar.thumb_hover_color"),
                }),
            ],
            title_bar_fill: Some(t.window.title_bar_background),
            line_height: Some((d.line_height, "defaults.line_height")),
            groove_width: Some((sb.groove_width, "scrollbar.groove_width")),
            thumb_width: Some((sb.thumb_width, "scrollbar.thumb_width")),
            window_shadow: t.window.border.shadow_enabled,
            popup_shadow: d.border.shadow_enabled,
            window_drop: None,
            popup_drop: None,
        }
    }
}

/// A length sink written where `read` is stated.
fn set_length(sink: &mut f32, read: Read<f32>, own: f32, notes: &mut Vec<Note>) {
    if let Some((v, path)) = read {
        *sink = length(path, v, own, notes);
    }
}

/// The base style of `input.scheme` (§3.4) from the 0.7.2 model.
#[cfg(test)]
pub(crate) fn base_style(input: &BuildInput<'_>, notes: &mut Vec<Note>) -> egui::Style {
    let src = BaseSource::old(input.theme, input.prefs, input.layout);
    base_style_from(input.scheme, input.row_height, &src, false, notes)
}

/// The base style of `scheme` (§3.4): egui's own style for the scheme, with what `src` states
/// written into it. `row_height` is epaint's Body row (§6.15). With `rule_0`, a hover or press
/// `src` states nothing for takes egui's own treatment (spec §10, rule 0, the 0.8.0 model's);
/// else the 0.7.2 model's copy (§6.1).
pub(crate) fn base_style_from(
    scheme: egui::Theme,
    row_height: Option<f32>,
    src: &BaseSource,
    rule_0: bool,
    notes: &mut Vec<Note>,
) -> egui::Style {
    let own = scheme.default_style();
    let mut s = scheme.default_style();
    let unstated = if rule_0 {
        Unstated::Egui(&own.visuals.widgets)
    } else {
        Unstated::Copy
    };

    // §8.5: the five slots, sizes only — the families stay Proportional / Monospace (§8.1)
    let slots = [
        TextStyle::Small,
        TextStyle::Body,
        TextStyle::Monospace,
        TextStyle::Button,
        TextStyle::Heading,
    ];
    for (slot, read) in slots.into_iter().zip(src.sizes) {
        if let (Some(font), Some(own_font), Some((size, path))) = (
            s.text_styles.get_mut(&slot),
            own.text_styles.get(&slot),
            read,
        ) {
            font.size = sanitised_size(path, size, own_font.size, notes);
        }
    }

    // §5.1 foundation and §5.9 base owners: visuals
    let color = |sink: &mut egui::Color32, c: Option<Rgba>| {
        if let Some(c) = c {
            *sink = to_color32(c);
        }
    };
    let v = &mut s.visuals;
    color(&mut v.panel_fill, src.window_fill.map(|(c, _)| c));
    if let Some(c) = src.muted {
        v.weak_text_color = Some(to_color32(c));
    }
    color(&mut v.window_shadow.color, src.shadow); // geometry egui's unless stated; `apply_base` gates it (§6.14)
    color(&mut v.popup_shadow.color, src.shadow);
    // a stated drop shadow is drawn as stated, geometry and colour
    if let Some(d) = &src.window_drop {
        v.window_shadow = d.shadow(v.window_shadow, notes);
    }
    if let Some(d) = &src.popup_drop {
        v.popup_shadow = d.shadow(v.popup_shadow, notes);
    }
    color(&mut v.hyperlink_color, src.link);
    color(&mut v.selection.bg_fill, src.selection);
    color(&mut v.selection.stroke.color, src.selection_text); // width stays egui's (§5.1)
    color(&mut v.error_fg_color, src.danger);
    color(&mut v.warn_fg_color, src.warning);
    if let Some((r, path)) = src.radius_lg {
        v.menu_corner_radius = radius(path, own.visuals.menu_corner_radius, r, notes);
    }
    let [radius_path, width_path] = src.border_paths;
    if let Some(w) = src.border.width {
        v.window_stroke.width = stroke(
            width_path,
            own.visuals.window_stroke,
            own.visuals.window_stroke.color,
            w,
            notes,
        )
        .width;
    }
    color(&mut v.window_stroke.color, src.border.color);
    if let Some((o, path)) = src.disabled_opacity {
        v.disabled_alpha = opacity(path, o, own.visuals.disabled_alpha, notes);
    }
    color(&mut v.window_fill, src.menu_fill); // base owner of window_fill (§5.9)
    // egui paints the scroll-bar groove from `extreme_bg_color`, at the three
    // `*_background_opacity` when floating and at 1 when solid
    // (`egui/src/containers/scroll_area.rs:1485-1511`). An overlay bar whose stated track is fully
    // transparent has no groove: its opacities are written 0 below, and the slot serves its other
    // readers, `Frame::canvas` (`egui/src/containers/frame.rs:231`) and a role-less `ProgressBar`
    // (`egui/src/widgets/progress_bar.rs:140`), with egui's own meaning of it, "e.g. TextEdit
    // background" (`egui/src/style.rs:1513`). A solid bar keeps its stated track there.
    let no_groove = src.overlay_scrollbar && src.track.is_some_and(|c| c.a == 0);
    color(
        &mut v.extreme_bg_color,
        if no_groove { src.input_fill } else { src.track },
    );
    color(&mut v.faint_bg_color, src.alternate_row);
    if let Some(c) = src.input_fill {
        v.text_edit_bg_color = Some(to_color32(c));
    }
    color(&mut v.text_cursor.stroke.color, src.caret); // width stays egui's (§5.4)
    // the caret's blink, the theme's milliseconds as egui's seconds; a theme that states no blink
    // keeps egui's own whole, and egui has no time-out, so `input.caret_blink_timeout` has no sink
    // (the caret blink's rationale, B5)
    if let Some(off) = src.blink_off_ms {
        v.text_cursor.blink = off != 0;
        v.text_cursor.off_duration = (f64::from(off) / 1000.0) as f32;
        if let Some(on) = src.blink_on_ms {
            v.text_cursor.on_duration = (f64::from(on) / 1000.0) as f32;
        }
    }
    v.slider_trailing_fill = true; // `slider.fill_color` is invisible without it (§5.5)
    // `slider.thumb_diameter` is a diameter, so a round knob; egui's `Rect { aspect_ratio: 0.75 }`
    // (`egui/src/style.rs:1553`) has no theme value behind it (§5.9, §6.6)
    v.handle_shape = egui::style::HandleShape::Circle;
    if let Some((r, path)) = src.window_radius {
        v.window_corner_radius = radius(path, own.visuals.window_corner_radius, r, notes);
    }

    // spacing
    let sp = &mut s.spacing;
    let osp = &own.spacing;
    set_length(
        &mut sp.interact_size.y,
        src.min_height,
        osp.interact_size.y,
        notes,
    ); // .x stays inherited (§7.5)
    sp.button_padding = button_padding_of(
        src.button_padding.paths,
        src.button_padding.values,
        src.button.border.width,
        osp.button_padding,
        notes,
    );
    set_length(
        &mut sp.icon_width,
        src.indicator_width,
        osp.icon_width,
        notes,
    );
    set_length(&mut sp.icon_spacing, src.label_gap, osp.icon_spacing, notes);
    set_length(
        &mut sp.slider_rail_height,
        src.rail_height,
        osp.slider_rail_height,
        notes,
    );
    set_length(&mut sp.combo_width, src.combo_width, osp.combo_width, notes);
    set_length(
        &mut sp.tooltip_width,
        src.tooltip_width,
        osp.tooltip_width,
        notes,
    );
    set_length(
        &mut sp.scroll.handle_min_length,
        src.min_thumb,
        osp.scroll.handle_min_length,
        notes,
    );
    sp.scroll.foreground_color = false; // the handle reads `bg_fill` (§5.5)
    if no_groove {
        sp.scroll.dormant_background_opacity = 0.0;
        sp.scroll.active_background_opacity = 0.0;
        sp.scroll.interact_background_opacity = 0.0;
    }
    sp.window_margin = margin_of(
        src.window_padding.paths,
        osp.window_margin,
        src.window_padding.values,
        notes,
    );
    if let Some(gap) = src.widget_gap {
        // §6.16: one number, an asymmetric sink; a non-finite gap keeps egui's own, reported
        if gap.is_finite() {
            sp.item_spacing = egui::Vec2::splat(clamp_length(gap));
        } else {
            push_note(
                notes,
                Note::ValueSanitised {
                    path: "layout.widget_gap",
                },
            );
        }
    }

    // a theme that states no delay keeps egui's own
    if let Some(delay) = src.tooltip_delay {
        s.interaction.tooltip_delay = delay;
    }

    let b = &src.button;
    let w = &mut s.visuals.widgets;
    let ow = &own.visuals.widgets;
    // noninteractive: frames, separators, group boxes and plain labels (§5.9, §6.1)
    color(&mut w.noninteractive.fg_stroke.color, src.text);
    if let Some((c, path)) = src.window_fill {
        w.noninteractive.bg_fill = to_color32(c);
        super::note_transparent_fill(w.noninteractive.bg_fill, path, notes);
        w.noninteractive.weak_bg_fill = to_color32(c);
    }
    if let Some(width) = src.border.width {
        w.noninteractive.bg_stroke.width = stroke(
            width_path,
            ow.noninteractive.bg_stroke,
            ow.noninteractive.bg_stroke.color,
            width,
            notes,
        )
        .width;
    }
    color(&mut w.noninteractive.bg_stroke.color, src.border.color);
    if let Some(r) = src.border.radius {
        w.noninteractive.corner_radius =
            radius(radius_path, ow.noninteractive.corner_radius, r, notes);
    }
    // the four interactive entries: what every unscoped control draws with — `theme.button` (§6.1)
    let [idle, hover, active] = b.fill;
    write_states_with(
        w,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Weak,
                idle,
                hover,
                active,
                layer: Layer::of_states(rule_0),
            }),
            text: Some(TextSource {
                idle: b.label[0],
                hover: b.label[1],
                // egui's strong text is `active.text_color()` (`egui/src/style.rs:1147-1149`):
                // the panel's text, not the pressed button's; the Button cell keeps that (§5.3)
                active: src.text,
                in_noninteractive: false, // the base's plain text is the window's
            }),
            border: Some(BorderSource {
                border: b.border,
                paths: b.border_paths,
                entries: BorderEntries::Interactive,
                align: b.align,
            }),
            open: OpenFrom::Inactive,
        },
        unstated,
        notes,
    );
    // the hovered button's border, which a pressed one keeps, and the focused one's; egui's
    // `active` is press and keyboard focus alike (`Response::widget_state`, egui 0.37.0
    // src/widget_style/mod.rs:212-222). Each over the fill its entry paints (`Line::over`).
    state_borders(
        w,
        b.state_border,
        b.align,
        Some(FillField::Weak),
        unstated,
        notes,
    );
    // `bg_fill`: the scrollbar thumb, which every unscoped `ScrollArea` handle paints (§5.9)
    let [thumb, thumb_hover, _] = src.thumb;
    write_states_with(
        w,
        &StateSource {
            fill: Some(FillSource {
                field: FillField::Bg,
                idle: thumb,
                hover: thumb_hover,
                active: None, // D5 (§6.9): `derived::apply_base` writes `active.bg_fill`
                layer: Layer::AsGiven,
            }),
            text: None,
            border: None,
            open: OpenFrom::Inactive,
        },
        unstated,
        notes,
    );
    // the topmost window's title bar reads `open.weak_bg_fill` (`egui/src/containers/window.rs:1427`)
    color(&mut w.open.weak_bg_fill, src.title_bar_fill);
    // §6.1: a hover or press changes only what the platform states, so on the 0.7.2 model every
    // entry keeps `inactive`'s stroke width — egui's stock 1.5 / 2.0 (`egui/src/style.rs:1703`,
    // `:1711`) never appear; §6.6's slider knob relies on one width in every state. The theme
    // states no text-stroke width, so under rule 0 a hover and a press take egui's own where
    // egui's entries change it. Every cell inherits it.
    let width = w.inactive.fg_stroke.width;
    let own_width = |e: &egui::style::WidgetVisuals| e.fg_stroke.width;
    let hovered = unstated.hovered(width, own_width);
    w.active.fg_stroke.width = unstated.active(width, hovered, own_width);
    w.hovered.fg_stroke.width = hovered;
    w.open.fg_stroke.width = width;

    // §6.15: the line spacing, from the Body size the atlas writes and the row `Builder::build` measured
    if let Some((line_height, path)) = src.line_height {
        if !line_height.is_finite() {
            push_note(notes, Note::ValueSanitised { path });
        }
        if let Some(body) = s.text_styles.get(&TextStyle::Body) {
            s.spacing.extra_text_line_spacing = line_spacing(line_height, body.size, row_height);
        }
    }
    crate::style::derived::apply_base(&mut s, src, notes);
    s
}

/// §8.5's rule on a size already scaled: the size when it is a positive normal `f32`, else
/// `own` — egui's own size for that slot — with a `Note::ValueSanitised` for `path`.
pub(crate) fn sanitised_size(path: &'static str, s: f32, own: f32, notes: &mut Vec<Note>) -> f32 {
    if s.is_normal() && s > 0.0 {
        s
    } else {
        push_note(notes, Note::ValueSanitised { path });
        own
    }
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
    use egui::{FontFamily, TextStyle};
    use native_theme::next::{
        ListQuery, Orientation, PartStyle, Preset, ResolvedTheme, StyleQuery, TextStated,
        TextStyle as NextText, Theme, ThemeContext, WidgetState, WindowState,
    };

    use super::*;
    use crate::Note;
    use crate::convert::{clamp_length, to_corner_radius, to_margin, unit_interval};
    use crate::next::build::base_source;
    use crate::next::{fill_of, padding_of, radius_of, stroke_width_of, to_color32};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn resolved(preset: Preset, scheme: egui::Theme) -> ResolvedTheme {
        Theme::preset(preset).resolve(&match scheme {
            egui::Theme::Light => ThemeContext::light(),
            egui::Theme::Dark => ThemeContext::dark(),
        })
    }

    /// The base style of `r` on the 0.8.0 model, with every note its reads and its build made.
    fn build(
        scheme: egui::Theme,
        r: &ResolvedTheme,
        row_height: Option<f32>,
    ) -> (egui::Style, Vec<Note>) {
        let mut notes = Vec::new();
        let src = base_source(r, &mut notes);
        let s = base_style_from(scheme, row_height, &src, true, &mut notes);
        (s, notes)
    }

    /// The base style of `src`, a source a test changed.
    fn build_from(
        scheme: egui::Theme,
        src: &BaseSource,
        row_height: Option<f32>,
    ) -> (egui::Style, Vec<Note>) {
        let mut notes = Vec::new();
        let s = base_style_from(scheme, row_height, src, true, &mut notes);
        (s, notes)
    }

    fn source(r: &ResolvedTheme) -> BaseSource {
        base_source(r, &mut Vec::new())
    }

    /// The part's fill as egui takes it, else `own`.
    fn fill_or(part: &PartStyle, home: &'static str, own: egui::Color32) -> egui::Color32 {
        fill_of(part, home).ok().flatten().unwrap_or(own)
    }

    /// The text's size where stated, else `own`.
    fn size_or(text: &NextText, own: f32) -> f32 {
        if text.stated.contains(TextStated::SIZE_PX) {
            text.size_px
        } else {
            own
        }
    }

    /// A length where stated, clamped as the sink takes it, else `own`.
    fn length_or(v: Option<f32>, own: f32) -> f32 {
        v.map_or(own, clamp_length)
    }

    /// Every non-`Widgets` sink of §5.1 and §5.9 holds its home through the row's conversion,
    /// on a light and a dark theme, and every untouched field keeps egui's own value.
    #[test]
    fn the_base_style_writes_its_rows_and_nothing_else() -> TestResult {
        for (preset, scheme) in [
            (Preset::Adwaita, egui::Theme::Light),
            (Preset::KdeBreeze, egui::Theme::Dark),
        ] {
            let r = resolved(preset, scheme);
            let c = &r.colors;
            let ty = &r.typography;
            let own = scheme.default_style();
            let (s, notes) = build(scheme, &r, None);
            assert!(
                notes.is_empty(),
                "{preset:?}: a bundled preset needs no sanitising: {notes:?}"
            );

            // §8.5: the five slots, sizes only; families never written (§8.1)
            let size = |slot: TextStyle| s.text_styles.get(&slot).unwrap().size;
            let own_size = |slot: TextStyle| own.text_styles.get(&slot).unwrap().size;
            assert_eq!(
                size(TextStyle::Small),
                size_or(
                    &ty.over_body(ty.caption.as_ref()),
                    own_size(TextStyle::Small)
                )
            );
            assert_eq!(
                size(TextStyle::Body),
                size_or(&ty.body, own_size(TextStyle::Body))
            );
            assert_eq!(
                size(TextStyle::Monospace),
                size_or(&ty.monospace, own_size(TextStyle::Monospace))
            );
            assert_eq!(
                size(TextStyle::Button),
                size_or(
                    &r.button.label(WidgetState::NONE),
                    own_size(TextStyle::Button)
                )
            );
            assert_eq!(
                size(TextStyle::Heading),
                size_or(
                    &ty.over_body(ty.headline.as_ref()),
                    own_size(TextStyle::Heading)
                )
            );
            assert_eq!(s.text_styles.len(), 5);
            for (slot, font) in &s.text_styles {
                let want = if *slot == TextStyle::Monospace {
                    FontFamily::Monospace
                } else {
                    FontFamily::Proportional
                };
                assert_eq!(font.family, want, "{slot:?}");
            }

            // §5.1 foundation, §5.9 base owners
            let v = &s.visuals;
            let frame = r.window.frame(WindowState::default());
            assert_eq!(
                v.panel_fill,
                c.window
                    .background
                    .map_or(own.visuals.panel_fill, to_color32)
            );
            assert_eq!(
                v.weak_text_color,
                c.window
                    .foreground_muted
                    .map(to_color32)
                    .or(own.visuals.weak_text_color)
            );
            assert_eq!(v.window_shadow.color, to_color32(c.shadow));
            assert_eq!(v.popup_shadow.color, to_color32(c.shadow));
            let stated_drop = source(&r).window_drop.is_some();
            if !stated_drop {
                assert_eq!(
                    (
                        v.window_shadow.offset,
                        v.window_shadow.blur,
                        v.window_shadow.spread
                    ),
                    (
                        own.visuals.window_shadow.offset,
                        own.visuals.window_shadow.blur,
                        own.visuals.window_shadow.spread
                    ),
                    "{preset:?}: no drop shadow stated, egui's geometry"
                );
            }
            assert_eq!(v.hyperlink_color, to_color32(c.link));
            assert_eq!(v.selection.bg_fill, to_color32(c.selection.background));
            assert_eq!(v.selection.stroke.color, to_color32(c.selection.foreground));
            assert_eq!(v.selection.stroke.width, own.visuals.selection.stroke.width);
            assert_eq!(v.error_fg_color, to_color32(c.error.fill));
            assert_eq!(v.warn_fg_color, to_color32(c.warning.fill));
            assert_eq!(
                v.menu_corner_radius,
                to_corner_radius(own.visuals.menu_corner_radius, r.layout.corner_radius_lg)
            );
            assert_eq!(
                v.window_stroke.color,
                c.window
                    .border
                    .map_or(own.visuals.window_stroke.color, to_color32)
            );
            assert_eq!(v.window_stroke.width, clamp_length(r.layout.border_width));
            assert_eq!(v.disabled_alpha, unit_interval(c.disabled_opacity));
            assert_eq!(
                v.window_fill,
                fill_or(
                    &r.menu.panel(WidgetState::NONE),
                    "menu.panel(NONE).fill",
                    own.visuals.window_fill
                )
            );
            assert_eq!(
                v.extreme_bg_color,
                fill_or(
                    &r.scrollbar.track(WidgetState::NONE),
                    "scrollbar.track(NONE).fill",
                    own.visuals.extreme_bg_color
                )
            );
            assert_eq!(
                v.faint_bg_color,
                fill_or(
                    &r.list
                        .row(ListQuery::new(WidgetState::NONE).alternate(true)),
                    "list.row(NONE; alternate=true).fill",
                    own.visuals.faint_bg_color
                )
            );
            assert_eq!(
                v.text_edit_bg_color,
                fill_of(&r.input.field(WidgetState::NONE), "input.field(NONE).fill")?
                    .or(own.visuals.text_edit_bg_color)
            );
            assert_eq!(v.text_cursor.stroke.color, to_color32(c.caret));
            assert_eq!(
                v.text_cursor.stroke.width,
                own.visuals.text_cursor.stroke.width
            );
            let oc = &own.visuals.text_cursor;
            let blink = match (r.caret.blink_on_ms, r.caret.blink_off_ms) {
                (on, Some(off)) => (
                    off != 0,
                    on.map_or(oc.on_duration, |ms| ms as f32 / 1000.0),
                    off as f32 / 1000.0,
                ),
                (_, None) => (oc.blink, oc.on_duration, oc.off_duration),
            };
            assert_eq!(
                (
                    v.text_cursor.blink,
                    v.text_cursor.on_duration,
                    v.text_cursor.off_duration
                ),
                blink,
                "{preset:?}: the caret's blink in seconds"
            );
            assert!(v.slider_trailing_fill);
            assert_eq!(v.handle_shape, egui::style::HandleShape::Circle);
            assert_eq!(
                v.window_corner_radius,
                radius_of(&frame).map_or(own.visuals.window_corner_radius, |radius| {
                    to_corner_radius(own.visuals.window_corner_radius, radius)
                })
            );

            let sp = &s.spacing;
            let osp = &own.spacing;
            let rest = r.button.body(WidgetState::NONE);
            assert_eq!(
                sp.interact_size.y,
                length_or(rest.min_size[1], osp.interact_size.y)
            );
            assert_eq!(
                sp.interact_size.x, osp.interact_size.x,
                "§7.5: .x stays inherited"
            );
            assert_eq!(
                sp.button_padding,
                button_padding_of(
                    ["", "", "", ""],
                    padding_of(&rest),
                    stroke_width_of(&rest),
                    osp.button_padding,
                    &mut Vec::new()
                )
            );
            assert_eq!(
                sp.icon_width,
                length_or(
                    r.checkbox.indicator(WidgetState::NONE).min_size[0],
                    osp.icon_width
                )
            );
            assert_eq!(sp.icon_spacing, clamp_length(r.checkbox.label_gap));
            let horizontal =
                StyleQuery::new(WidgetState::NONE).orientation(Orientation::Horizontal);
            assert_eq!(
                sp.slider_rail_height,
                length_or(
                    r.slider.track(horizontal).min_size[1],
                    osp.slider_rail_height
                )
            );
            assert_eq!(
                sp.combo_width,
                length_or(
                    r.combo_box.field(WidgetState::NONE).min_size[0],
                    osp.combo_width
                )
            );
            assert_eq!(
                sp.tooltip_width,
                length_or(r.tooltip.panel.max_size[0], osp.tooltip_width)
            );
            assert_eq!(
                sp.scroll.handle_min_length,
                clamp_length(r.scrollbar.min_thumb_length)
            );
            assert!(!sp.scroll.foreground_color);
            assert_eq!(
                sp.window_margin,
                to_margin(osp.window_margin, padding_of(&frame))
            );
            assert_eq!(
                sp.item_spacing,
                r.layout
                    .widget_gap
                    .map_or(osp.item_spacing, |gap| egui::Vec2::splat(clamp_length(gap))),
                "the layout's gap, else egui's"
            );
            assert_eq!(
                sp.extra_text_line_spacing, 0.0,
                "no row height: egui's 0.0 (§6.15)"
            );

            // untouched: egui's own (§3.4)
            assert_eq!(v.dark_mode, own.visuals.dark_mode);
            assert_eq!(v.text_options, own.visuals.text_options);
            assert_eq!(v.code_bg_color, own.visuals.code_bg_color);
            assert_eq!(sp.menu_margin, osp.menu_margin);
            assert_eq!(sp.combo_height, osp.combo_height);
            assert_eq!(sp.text_edit_width, osp.text_edit_width);
            assert_eq!(sp.slider_width, osp.slider_width);
            assert_eq!(sp.default_area_size, osp.default_area_size);
            assert_eq!(sp.indent, osp.indent);
            assert_eq!(
                s.interaction.tooltip_delay,
                r.timings
                    .tooltip_show_ms
                    .map_or(own.interaction.tooltip_delay, |ms| ms as f32 / 1000.0),
                "{preset:?}: timings.tooltip_show_ms in seconds, else egui's own"
            );
            assert_eq!(
                egui::style::Interaction {
                    tooltip_delay: own.interaction.tooltip_delay,
                    ..s.interaction.clone()
                },
                own.interaction,
                "every other Interaction field is egui's own"
            );
            assert_eq!(s.animation_time, own.animation_time);
            assert_eq!(s.override_font_id, None);
            assert_eq!(v.override_text_color, None);
        }
        Ok(())
    }

    /// egui paints the scroll-bar groove from `extreme_bg_color`, at the three
    /// `*_background_opacity` when floating and at 1 when solid
    /// (`egui/src/containers/scroll_area.rs:1485-1511`). An overlay bar whose stated track is
    /// fully transparent has no groove: the opacities are 0 and the slot takes the input
    /// background, egui's own meaning of it (`egui/src/style.rs:1513`). A solid bar's
    /// transparent track (windows-11, kde-breeze) and an opaque one (material-3) stay in the slot.
    #[test]
    fn a_clear_overlay_track_leaves_the_slot_to_the_input_background() -> TestResult {
        let opacities = |s: &egui::Style| {
            let sc = &s.spacing.scroll;
            [
                sc.dormant_background_opacity,
                sc.active_background_opacity,
                sc.interact_background_opacity,
            ]
        };
        let track = |r: &ResolvedTheme| {
            fill_of(
                &r.scrollbar.track(WidgetState::NONE),
                "scrollbar.track(NONE).fill",
            )
        };
        for (preset, scheme) in [
            (Preset::MacosMonterey, egui::Theme::Light),
            (Preset::MacosMonterey, egui::Theme::Dark),
            (Preset::MacosTahoe, egui::Theme::Light),
        ] {
            let r = resolved(preset, scheme);
            assert!(r.scrollbar.overlay_mode, "{preset:?}: an overlay bar");
            assert_eq!(
                track(&r)?.map(|c| c.a()),
                Some(0),
                "{preset:?}: a clear track"
            );
            let (s, notes) = build(scheme, &r, None);
            assert!(notes.is_empty(), "{preset:?}: {notes:?}");
            assert_eq!(
                Some(s.visuals.extreme_bg_color),
                fill_of(&r.input.field(WidgetState::NONE), "input.field(NONE).fill")?,
                "{preset:?} {scheme:?}"
            );
            assert_eq!(opacities(&s), [0.0; 3], "{preset:?} {scheme:?}");
        }
        assert_eq!(
            track(&resolved(Preset::Material3, egui::Theme::Light))?.map(|c| c.a()),
            Some(255),
            "material-3: the opaque-track witness"
        );
        for (preset, scheme) in [
            (Preset::KdeBreeze, egui::Theme::Light),
            (Preset::Windows11, egui::Theme::Light),
            (Preset::Windows11, egui::Theme::Dark),
            (Preset::Material3, egui::Theme::Light),
        ] {
            let r = resolved(preset, scheme);
            let (s, _) = build(scheme, &r, None);
            assert_eq!(
                Some(s.visuals.extreme_bg_color),
                track(&r)?,
                "{preset:?} {scheme:?}"
            );
            assert_eq!(
                opacities(&s),
                opacities(&scheme.default_style()),
                "{preset:?} {scheme:?}: egui's own"
            );
        }
        let r = resolved(Preset::Windows11, egui::Theme::Light);
        assert!(
            !r.scrollbar.overlay_mode && track(&r)?.is_some_and(|c| c.a() == 0),
            "windows-11 states its transparent track in solid mode"
        );
        Ok(())
    }

    /// §6.16: a stated gap is `Vec2::splat`, a `None` keeps egui's asymmetric default, a
    /// non-finite gap keeps it too and is reported.
    #[test]
    fn widget_gap_is_splat_or_egui_own() {
        let mut r = resolved(Preset::Adwaita, egui::Theme::Light);
        let own = egui::Theme::Light.default_style();
        r.layout.widget_gap = Some(11.0);
        let (s, notes) = build(egui::Theme::Light, &r, None);
        assert_eq!(s.spacing.item_spacing, egui::Vec2::splat(11.0));
        assert!(notes.is_empty(), "{notes:?}");
        r.layout.widget_gap = None;
        let (s, notes) = build(egui::Theme::Light, &r, None);
        assert_eq!(s.spacing.item_spacing, own.spacing.item_spacing);
        assert!(notes.is_empty(), "{notes:?}");
        r.layout.widget_gap = Some(f32::NAN);
        let (s, notes) = build(egui::Theme::Light, &r, None);
        assert_eq!(s.spacing.item_spacing, own.spacing.item_spacing);
        assert_eq!(
            notes,
            vec![Note::ValueSanitised {
                path: "layout.widget_gap"
            }]
        );
    }

    /// `timings.tooltip_show_ms` is milliseconds, egui's `tooltip_delay` seconds
    /// (`egui/src/style.rs:928`); a theme that states none keeps egui's own.
    #[test]
    fn tooltip_delay_is_the_themes_in_seconds_or_egui_own() {
        let own = egui::Theme::Light.default_style();
        for (preset, ms) in [(Preset::KdeBreeze, 700_u16), (Preset::Material3, 0)] {
            let r = resolved(preset, egui::Theme::Light);
            assert_eq!(r.timings.tooltip_show_ms, Some(u32::from(ms)), "{preset:?}");
            let (s, notes) = build(egui::Theme::Light, &r, None);
            assert_eq!(
                s.interaction.tooltip_delay,
                f32::from(ms) / 1000.0,
                "{preset:?}"
            );
            assert!(notes.is_empty(), "{preset:?}: {notes:?}");
        }
        let mut r = resolved(Preset::Adwaita, egui::Theme::Light);
        r.timings.tooltip_show_ms = Some(u32::from(u16::MAX));
        let (s, _) = build(egui::Theme::Light, &r, None);
        assert_eq!(s.interaction.tooltip_delay, 65.535);
        r.timings.tooltip_show_ms = None;
        let (s, _) = build(egui::Theme::Light, &r, None);
        assert_eq!(s.interaction.tooltip_delay, own.interaction.tooltip_delay);
    }

    /// `caret.blink_on_ms` and `blink_off_ms` are milliseconds, egui's `TextCursorStyle`
    /// durations seconds; a hidden duration of 0 is no blink, and a theme that states no blink
    /// keeps egui's own three values.
    #[test]
    fn caret_blink_is_the_themes_in_seconds_or_egui_own() {
        let blink_of = |s: &egui::Style| {
            let c = &s.visuals.text_cursor;
            (c.blink, c.on_duration, c.off_duration)
        };
        let own = blink_of(&egui::Theme::Light.default_style());

        let r = resolved(Preset::Ios13, egui::Theme::Light);
        let (s, notes) = build(egui::Theme::Light, &r, None);
        assert_eq!(blink_of(&s), (true, 0.65, 0.35), "ios-13");
        assert!(notes.is_empty(), "ios-13: {notes:?}");

        // 0.7.2's catppuccin-mocha preset stated no blink; on the 0.8.0 model a palette states
        // colours alone, and the macOS presets are the bundled themes that state none
        let r = resolved(Preset::MacosTahoe, egui::Theme::Dark);
        assert_eq!(
            (r.caret.blink_on_ms, r.caret.blink_off_ms),
            (None, None),
            "macos-tahoe states no blink"
        );
        let (s, notes) = build(egui::Theme::Dark, &r, None);
        assert_eq!(
            blink_of(&s),
            blink_of(&egui::Theme::Dark.default_style()),
            "macos-tahoe"
        );
        assert!(notes.is_empty(), "macos-tahoe: {notes:?}");

        let mut r = resolved(Preset::Adwaita, egui::Theme::Light);
        r.caret.blink_on_ms = Some(600);
        r.caret.blink_off_ms = Some(0);
        let (s, notes) = build(egui::Theme::Light, &r, None);
        assert_eq!(blink_of(&s), (false, 0.6, 0.0), "adwaita, no blink");
        assert!(notes.is_empty(), "adwaita, no blink: {notes:?}");

        r.caret.blink_off_ms = None;
        let (s, notes) = build(egui::Theme::Light, &r, None);
        assert_eq!(blink_of(&s), own, "adwaita, no hidden duration");
        assert!(notes.is_empty(), "adwaita, no hidden duration: {notes:?}");
    }

    /// §6.15: the delta between the theme's line box and the row, floored at egui's 0.0.
    #[test]
    fn line_spacing_is_the_theme_line_box_less_the_row() {
        let mut r = resolved(Preset::Adwaita, egui::Theme::Light);
        assert!(r.typography.body.stated.contains(TextStated::SIZE_PX));
        let size = r.typography.body.size_px;
        let row = 1.0 * size; // a row exactly one em tall
        r.typography.line_height_multiplier = 1.5;
        let (s, _) = build(egui::Theme::Light, &r, Some(row));
        assert_eq!(
            s.spacing.extra_text_line_spacing,
            clamp_length(1.5 * size - row)
        );
        r.typography.line_height_multiplier = 0.8; // a line box below the row: the floor
        let (s, _) = build(egui::Theme::Light, &r, Some(row));
        assert_eq!(s.spacing.extra_text_line_spacing, 0.0);
        r.typography.line_height_multiplier = f32::INFINITY;
        let (s, notes) = build(egui::Theme::Light, &r, Some(row));
        assert_eq!(s.spacing.extra_text_line_spacing, 0.0);
        assert!(notes.contains(&Note::ValueSanitised {
            path: "typography.line_height_multiplier"
        }));
    }

    /// §8.5: a size that is not a positive normal `f32` keeps egui's own for the slot, once
    /// reported per home.
    #[test]
    fn a_bad_text_size_keeps_egui_own_and_is_reported() {
        let own = egui::Theme::Light.default_style();
        for bad in [f32::NAN, f32::INFINITY, 0.0, -12.0, 1e-45] {
            let mut r = resolved(Preset::Adwaita, egui::Theme::Light);
            assert!(r.typography.body.stated.contains(TextStated::SIZE_PX));
            r.typography.body.size_px = bad;
            let (s, notes) = build(egui::Theme::Light, &r, None);
            assert_eq!(
                s.text_styles.get(&TextStyle::Body).unwrap().size,
                own.text_styles.get(&TextStyle::Body).unwrap().size,
                "{bad}"
            );
            assert_eq!(
                notes
                    .iter()
                    .filter(|n| **n
                        == Note::ValueSanitised {
                            path: "typography.body.size_px"
                        })
                    .count(),
                1,
                "{bad}: once per home"
            );
        }
    }

    /// §7.2's emission rule: a non-finite radius, width, opacity or side keeps egui's own and
    /// is reported; a saturated margin side is reported as such.
    #[test]
    fn non_finite_and_saturated_values_are_reported() {
        let own = egui::Theme::Light.default_style();
        let mut r = resolved(Preset::Adwaita, egui::Theme::Light);
        r.layout.corner_radius_lg = f32::NAN;
        r.layout.border_width = f32::NEG_INFINITY;
        r.colors.disabled_opacity = f32::INFINITY;
        let mut src = source(&r);
        let [top, _, _, left] = &mut src.window_padding.values;
        *left = Some(1000.0);
        *top = Some(f32::NAN);
        let (s, notes) = build_from(egui::Theme::Light, &src, None);
        assert_eq!(s.visuals.menu_corner_radius, own.visuals.menu_corner_radius);
        assert_eq!(
            s.visuals.window_stroke.width,
            own.visuals.window_stroke.width
        );
        assert_eq!(s.visuals.disabled_alpha, own.visuals.disabled_alpha);
        assert_eq!(s.spacing.window_margin.left, i8::MAX);
        assert_eq!(s.spacing.window_margin.top, own.spacing.window_margin.top);
        for note in [
            Note::ValueSanitised {
                path: "layout.corner_radius_lg",
            },
            Note::ValueSanitised {
                path: "layout.border_width",
            },
            Note::ValueSanitised {
                path: "colors.disabled_opacity",
            },
            Note::ValueSanitised {
                path: "window.frame(normal).padding.top",
            },
            Note::ValueSaturated {
                path: "window.frame(normal).padding.left",
            },
        ] {
            assert_eq!(notes.iter().filter(|n| **n == note).count(), 1, "{note:?}");
        }
    }
}
