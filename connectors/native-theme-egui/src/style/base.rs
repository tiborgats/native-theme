//! The base `Style` of one colour scheme (§3.4): §5.1's DIRECT rows, §5.9's base owners, the
//! five `text_styles` sizes (§8.5), `layout.widget_gap` (§6.16), the line spacing (§6.15) and
//! the tooltip delay.
//! The five `WidgetVisuals` entries are `states::write_states`'s.

use egui::TextStyle;
use native_theme::{FontHinting, TextCoverage};

use super::coverage::transfer;
use super::line::LineAlign;
use super::states::{
    BorderEntries, BorderSource, Edge, FillField, FillSource, Layer, OpenFrom, StateLine,
    StateSource, TextSource, Unstated, state_borders, write_states_with,
};
use super::{push_note, saturates_i8};
use crate::Note;
use crate::convert::{
    Rgba, button_padding_outside, clamp_length, finite_or, i8_from_f32_saturating,
    padding_with_lines, to_color32, to_corner_radius, to_margin, u8_from_f32_saturating,
    unit_interval,
};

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

/// A border stroke: the colour as converted, the width over the sink's own (the stroke width
/// rule, §7.2), a non-finite one reported for `width_path`. Every border colour is the
/// final line colour: `layout.border_opacity` is already folded into it, and no stroke
/// multiplies it again (docs/platform-facts.md §2.1.6).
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
    let widths = match line_width {
        Some(width) => [width; 4],
        None => [0.0; 4],
    };
    button_padding_of_lines(paths, sides, widths, own, notes)
}

/// [`button_padding_of`] with a line of its own width on each side, `line_widths` top, right,
/// bottom, left, as `convert::padding_with_lines` adds them.
pub(crate) fn button_padding_of_lines(
    paths: [&'static str; 4],
    sides: [Option<f32>; 4],
    line_widths: [f32; 4],
    own: egui::Vec2,
    notes: &mut Vec<Note>,
) -> egui::Vec2 {
    for (side, path) in sides.into_iter().zip(paths) {
        if side.is_some_and(|v| !v.is_finite()) {
            push_note(notes, Note::ValueSanitised { path });
        }
    }
    button_padding_outside(own, padding_with_lines(sides, line_widths))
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
#[derive(Clone, Copy)]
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

/// What the base style and [`crate::style::derived::apply_base`] read, from either model, each
/// value `None` where the theme states none, so that egui's own stays (0.8.0 spec §10, rule 0).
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
    /// Whether a view scrolls past the ends of its content and springs back.
    pub overscroll: Option<bool>,
    /// Whether the content fades out at the edges it goes on beyond.
    pub scroll_edge_fade: Option<bool>,
    pub track: Option<Rgba>,
    pub input_fill: Option<Rgba>,
    pub alternate_row: Option<Rgba>,
    pub caret: Option<Rgba>,
    pub caret_width: Read<f32>,
    /// The font hinting (the 0.8.3 spec, E15): `None` turns egui's off, the others leave it on
    /// (`fonts::face_data` has `Slight`'s part).
    pub hinting: Option<FontHinting>,
    /// How a glyph's coverage becomes its alpha ([`super::coverage::transfer`]).
    pub coverage: Option<TextCoverage>,
    /// The line under composed text ([`compose_lines`]), and the colour and size of the field's
    /// text it takes.
    pub composition: Option<CompositionLine>,
    pub input_text: Option<Rgba>,
    pub input_size: Read<f32>,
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
    /// The window after a tooltip in which the next shows without the delay, in egui's seconds.
    pub tooltip_grace: Option<f32>,
    /// How long egui's own fades last, in egui's seconds.
    pub animation_time: Option<f32>,
    pub button: ButtonStates,
    /// The scroll bar's thumb at rest, hovered and pressed.
    pub thumb: [Read<Rgba>; 3],
    pub title_bar_fill: Option<Rgba>,
    pub line_height: Read<f32>,
    /// The body's own line box, in logical pixels, where the theme states one: in place of
    /// `line_height` times the body's size (the 0.8.3 spec's S §3.1, the text line).
    pub body_line: Read<f32>,
    pub groove_width: Read<f32>,
    pub thumb_width: Read<f32>,
    /// The scroll bar's groove and its thumb with the pointer on the thumb, where both are
    /// stated.
    pub widened_bar: Option<[(f32, &'static str); 2]>,
    /// The distance between the thumb and the view's edge: of a bar laid over the content the one
    /// with the pointer on the thumb.
    pub thumb_margin: Read<f32>,
    pub window_shadow: bool,
    pub popup_shadow: bool,
    /// The window's and the popups' drop shadow where the theme states one; the 0.7.2 model
    /// states none, and egui's geometry stays.
    pub window_drop: Option<DropShadow>,
    pub popup_drop: Option<DropShadow>,
    /// Inline code's box and colour, `rich_text.code` and `rich_text.code_label`.
    pub code: CodeSource,
}

/// Inline code (`Ui::code`, `RichText::code`) as `rich_text` states it, each value `None` where
/// the theme states none, so that egui's own `CodeVisuals` keeps it.
pub(crate) struct CodeSource {
    /// `rich_text.code`'s fill, transparent where stated as none.
    pub fill: Option<Rgba>,
    /// `rich_text.code`'s line, transparent where stated as none.
    pub line: StateLine,
    pub radius: Read<f32>,
    pub padding: Sides,
    /// `rich_text.code_label`'s colour where it is not the text's own (`text`).
    pub text: Option<Rgba>,
}

/// The line `typography.composition_underline` states under composed text.
pub(crate) struct CompositionLine {
    pub kind: native_theme::DecorationKind,
    pub color: Option<Rgba>,
    pub thickness: Option<f32>,
}

/// The one outset shadow egui draws (`epaint-0.37.0/src/shadow.rs`, `Shadow`: an offset, a blur
/// and a spread in whole points, and a colour) where the theme states a shadow: the primary
/// drop shadow layer, its first outset one (0.8.0 spec §10, rule 2), with the home a note
/// names it by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DropShadow {
    pub offset: [f32; 2],
    pub blur: f32,
    pub spread: f32,
    pub color: Rgba,
    pub home: &'static str,
}

impl DropShadow {
    /// egui's `Shadow` of it, the carrier of the part's layers (the 0.8.3 spec, E10): each
    /// length rounded into its field, one the field cannot hold saturated, a non-finite one
    /// `own`'s and reported at the home (§7.2). Nothing is reported for what the field cannot
    /// hold: the install plugin draws the part's whole list in the carrier's place
    /// (`shadow::carrier`).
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
        let offset = |v: Option<f32>, own: i8| v.map_or(own, i8_from_f32_saturating);
        let offset = [offset(x, own.offset[0]), offset(y, own.offset[1])];
        let length = |v: Option<f32>, own: u8| v.map_or(own, u8_from_f32_saturating);
        let (blur, spread) = (length(blur, own.blur), length(spread, own.spread));
        egui::Shadow {
            offset,
            blur,
            spread,
            color: to_color32(self.color),
        }
    }
}

/// A length sink written where `read` is stated.
fn set_length(sink: &mut f32, read: Read<f32>, own: f32, notes: &mut Vec<Note>) {
    if let Some((v, path)) = read {
        *sink = length(path, v, own, notes);
    }
}

/// The five slots of `s`, each in the family the atlas named for the text whose size it holds
/// (the 0.8.3 spec, E2); a slot whose size the theme leaves unstated, or whose text keeps its
/// chain, keeps its family.
pub(crate) fn name_slots(
    s: &mut egui::Style,
    src: &BaseSource,
    families: Option<&crate::fonts::FontFamilies>,
) {
    let slots = [
        TextStyle::Small,
        TextStyle::Body,
        TextStyle::Monospace,
        TextStyle::Button,
        TextStyle::Heading,
    ];
    for (slot, read) in slots.into_iter().zip(src.sizes) {
        if let (Some(font), Some((_, path))) = (s.text_styles.get_mut(&slot), read) {
            font.family = crate::fonts::FontFamilies::of(families, path, &font.family);
        }
    }
}

/// The two lines egui draws under text an input method is composing, where the theme states
/// its line (the 0.8.3 spec, E15; K92 to K94): both the decoration's colour, else the field's
/// text colour, and its thickness, else that of the underline of the face the field's text is
/// drawn in, at the text's size; egui's own where neither is known. `None` draws no line; a kind
/// egui has no line for keeps egui's two and is reported.
pub(crate) fn compose_lines(
    s: &mut egui::Style,
    src: &BaseSource,
    (defs, families): (
        Option<&egui::FontDefinitions>,
        Option<&crate::fonts::FontFamilies>,
    ),
    notes: &mut Vec<Note>,
) {
    use native_theme::DecorationKind;
    let Some(line) = &src.composition else {
        return;
    };
    let body = s.text_styles.get(&TextStyle::Body).cloned();
    let ime = &mut s.visuals.ime_composition;
    let strokes = [
        &mut ime.active_underline_stroke,
        &mut ime.inactive_underline_stroke,
    ];
    match line.kind {
        DecorationKind::None => {
            for stroke in strokes {
                *stroke = egui::Stroke::NONE;
            }
        }
        DecorationKind::Underline => {
            // the font `Role::Input`'s cell gives the field's text (`roles::role_cell_from`)
            let font = body.map(|body| match src.input_size {
                Some((size, path)) => egui::FontId::new(
                    sanitised_size(path, size, body.size, &mut Vec::new()),
                    crate::fonts::FontFamilies::of(families, path, &body.family),
                ),
                None => body,
            });
            let face = defs.zip(font).and_then(|(defs, font)| {
                crate::fonts::FontFamilies::underline_thickness(families, defs, &font)
            });
            let path = "typography.composition_underline.thickness";
            for stroke in strokes {
                if let Some(color) = line.color.or(src.input_text) {
                    stroke.color = to_color32(color);
                }
                stroke.width = match line.thickness {
                    Some(stated) => length(path, stated, stroke.width, notes),
                    None => face.unwrap_or(stroke.width),
                };
            }
        }
        _ => push_note(
            notes,
            Note::Unmapped {
                path: "typography.composition_underline.kind",
            },
        ),
    }
}

/// The base style of `scheme` (§3.4): egui's own style for the scheme, with what `src` states
/// written into it. `row_height` is epaint's Body row (§6.15). A hover or press `src` states
/// nothing for takes egui's own treatment (0.8.0 spec §10, rule 0).
pub(crate) fn base_style_from(
    scheme: egui::Theme,
    row_height: Option<f32>,
    src: &BaseSource,
    notes: &mut Vec<Note>,
) -> egui::Style {
    let own = scheme.default_style();
    let mut s = scheme.default_style();
    let unstated = Unstated::Egui(&own.visuals.widgets);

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
    // `*_background_opacity` when floating and at 1 when solid (egui 0.38.0 `style/scroll.rs`
    // `ScrollStyle`: `dormant_background_opacity`, `active_background_opacity`,
    // `interact_background_opacity`; `containers/scroll_area.rs`, the bar's `background_opacity`
    // block). An overlay bar whose stated track is fully transparent has no groove: its opacities
    // are written 0 below, and the slot serves its other readers, `Frame::canvas`
    // (`containers/frame.rs`) and a role-less `ProgressBar` (`widgets/progress_bar.rs`,
    // `ProgressBar::ui`), with egui's own meaning of it, "e.g. TextEdit background"
    // (`style/visuals.rs`, `Visuals::light` and `Visuals::dark`). A solid bar keeps its stated
    // track there.
    let no_groove = src.overlay_scrollbar && src.track.is_some_and(|c| c.a == 0);
    color(
        &mut v.extreme_bg_color,
        if no_groove { src.input_fill } else { src.track },
    );
    color(&mut v.faint_bg_color, src.alternate_row);
    if let Some(c) = src.input_fill {
        v.text_edit_bg_color = Some(to_color32(c));
    }
    color(&mut v.text_cursor.stroke.color, src.caret);
    // a caret of no width would not be seen: a width not above 0 is none
    if let Some((width, path)) = src.caret_width {
        let cursor = &mut v.text_cursor.stroke;
        cursor.width = sanitised_size(path, width, cursor.width, notes);
    }
    // one `Context` has one setting for every face (`egui-0.38.0/src/context.rs`, `text_options`)
    if src.hinting == Some(FontHinting::None) {
        v.text_options.font_hinting = false;
    }
    // and one curve for every text, so the curve is the one of the theme's own text colour (egui's
    // where the theme states none), whatever colour a text has
    if let Some(coverage) = src.coverage {
        let text = src.text.map_or_else(
            || {
                let [r, g, b, _] = v.text_color().to_array();
                [r, g, b]
            },
            |c| [c.r, c.g, c.b],
        );
        if let Some(curve) = transfer(coverage, text) {
            v.text_options.color_transfer_function = curve;
        }
    }
    // inline code's box as `rich_text.code` states it, its fill, line, corners and padding (its
    // side margins); egui's own `CodeVisuals` where the theme states none (a grey fill, a
    // corner of 1, a margin of 2 at the sides). Its colour is `rich_text.code_label`'s only
    // where that is not the text's own: egui's `code.text_color` holds in every `Ui` (egui
    // 0.38.0 `widget_text.rs`, `RichText::get_text_color`), over a hovered button's or a
    // selected row's text, so code in the text's own colour takes the colour of the `Ui` it
    // stands in, as the text around it does
    let code = &src.code;
    color(&mut v.code.bg_color, code.fill);
    color(&mut v.code.stroke.color, code.line.color);
    if let Some((w, path)) = code.line.width {
        v.code.stroke.width =
            stroke(path, own.visuals.code.stroke, v.code.stroke.color, w, notes).width;
    }
    if let Some((r, path)) = code.radius {
        v.code.corner_radius = radius(path, own.visuals.code.corner_radius, r, notes);
    }
    v.code.margin = margin_of(
        code.padding.paths,
        own.visuals.code.margin,
        code.padding.values,
        notes,
    );
    if let Some(c) = code.text {
        v.code.text_color = Some(to_color32(c));
    }
    // the caret's blink, the theme's milliseconds as egui's seconds; a theme that states no blink
    // keeps egui's own whole; `caret.blink_timeout_ms` and `caret.fade_ms`, for which egui has no
    // field, are the install plugin's (`crate::caret`)
    if let Some(off) = src.blink_off_ms {
        v.text_cursor.blink = off != 0;
        v.text_cursor.off_duration = (f64::from(off) / 1000.0) as f32;
        if let Some(on) = src.blink_on_ms {
            v.text_cursor.on_duration = (f64::from(on) / 1000.0) as f32;
        }
    }
    v.slider_trailing_fill = true; // `slider.active_track(NONE).fill` is invisible without it (§5.5)
    // `slider.thumb(NONE).min_size[0]` is a diameter, so a round knob; egui's `Rect { aspect_ratio: 0.75 }`
    // (`egui/src/style.rs:1553`) has no theme value behind it (§5.9, §6.6)
    v.handle_shape = egui::style::HandleShape::Circle;
    if let Some((r, path)) = src.window_radius {
        v.window_corner_radius = radius(path, own.visuals.window_corner_radius, r, notes);
    }

    // a `DragValue` letters its unit in the button's own font, the Body, and its number in this
    // style, egui's `TextStyle::Button`, which a field's scope leaves at the push button's size
    // (egui 0.38.1 `src/widgets/drag_value.rs`): both in one
    s.drag_value_text_style = TextStyle::Body;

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
    if let Some(overscroll) = src.overscroll {
        sp.scroll.kinetic.rubber_band = overscroll;
    }
    // a theme that fades its edges states no strength: egui's own stays
    if src.scroll_edge_fade == Some(false) {
        sp.scroll.fade.strength = 0.0;
    }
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
    // the 0.8.3 spec's E3: egui's window, counted from the last pass a tooltip showed, then
    // holds the theme's, counted from the moment one was first shown (`native_tooltip`)
    if let Some(grace) = src.tooltip_grace {
        s.interaction.tooltip_grace_time = grace;
    }
    // the 0.8.3 spec's E16; under less motion than full `finish` writes 0 over it
    if let Some(time) = src.animation_time {
        s.animation_time = time;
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
                layer: Layer::AsGiven,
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
    w.active.fg_stroke.width = unstated.active(width, own_width);
    w.hovered.fg_stroke.width = hovered;
    w.open.fg_stroke.width = width;

    // §6.15: the line spacing, from the Body size the atlas writes and the row `Builder::build`
    // measured; where the body states its line box, that box as it is (0.8.3, S §3.1)
    if let Some((line, path)) = src.body_line {
        if !line.is_finite() {
            push_note(notes, Note::ValueSanitised { path });
        }
        s.spacing.extra_text_line_spacing = line_spacing(line, 1.0, row_height);
    } else if let Some((line_height, path)) = src.line_height {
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
    use native_theme::{
        ListQuery, Orientation, PartStated, PartStyle, Preset, ResolvedTheme, StyleQuery,
        TextStated, TextStyle as NtText, Theme, ThemeContext, WidgetState, WindowState,
    };

    use super::*;
    use crate::Note;
    use crate::convert::{clamp_length, to_corner_radius, to_margin, unit_interval};
    use crate::known_notes::unknown;
    use crate::mapping::build::base_source;
    use crate::{fill_of, padding_of, radius_of, stroke_width_of, to_color32};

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
        let s = base_style_from(scheme, row_height, &src, &mut notes);
        (s, notes)
    }

    /// The base style of `src`, a source a test changed.
    fn build_from(
        scheme: egui::Theme,
        src: &BaseSource,
        row_height: Option<f32>,
    ) -> (egui::Style, Vec<Note>) {
        let mut notes = Vec::new();
        let s = base_style_from(scheme, row_height, src, &mut notes);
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
    fn size_or(text: &NtText, own: f32) -> f32 {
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
                unknown(preset, &notes).is_empty(),
                "{preset:?}: a bundled preset needs no sanitising: {notes:?}"
            );

            // §8.5: the five slots, sizes only; families never written (§8.1)
            let size_in = |style: &egui::Style, slot: &TextStyle| {
                style
                    .text_styles
                    .get(slot)
                    .map(|font| font.size)
                    .ok_or(format!("{preset:?}: no {slot:?} slot"))
            };
            for (slot, text) in [
                (TextStyle::Small, ty.over_body(ty.caption.as_ref())),
                (TextStyle::Body, ty.body.clone()),
                (TextStyle::Monospace, ty.monospace.clone()),
                (TextStyle::Button, r.button.label(WidgetState::NONE)),
                (TextStyle::Heading, ty.over_body(ty.headline.as_ref())),
            ] {
                assert_eq!(
                    size_in(&s, &slot)?,
                    size_or(&text, size_in(&own, &slot)?),
                    "{preset:?} {slot:?}"
                );
            }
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
            let src = source(&r);
            if src.popup_drop.is_none() {
                assert_eq!(v.popup_shadow.color, to_color32(c.shadow));
            }
            let stated_drop = src.window_drop.is_some();
            if !stated_drop {
                assert_eq!(v.window_shadow.color, to_color32(c.shadow));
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
            // adwaita's overlay bar has no groove, so the slot is the field's; kde-breeze's is solid
            let track = fill_of(
                &r.scrollbar.track(WidgetState::NONE),
                "scrollbar.track(NONE).fill",
            )?;
            let no_groove = preset == Preset::Adwaita;
            assert_eq!(
                r.scrollbar.overlay_mode && track.is_some_and(|c| c.a() == 0),
                no_groove
            );
            let slot = if no_groove {
                fill_of(&r.input.field(WidgetState::NONE), "input.field(NONE).fill")?
            } else {
                track
            };
            assert_eq!(
                v.extreme_bg_color,
                slot.unwrap_or(own.visuals.extreme_bg_color)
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
                r.caret
                    .width
                    .unwrap_or(own.visuals.text_cursor.stroke.width)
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

            let code = &r.rich_text.code;
            let oc = &own.visuals.code;
            let line = match code.stroke {
                native_theme::Stroke::None if code.stated.contains(PartStated::STROKE) => {
                    Some(egui::Color32::TRANSPARENT)
                }
                _ => crate::stroke_color_of(code),
            };
            let text = crate::text_color_of(&r.rich_text.code_label)
                .filter(|&t| c.window.foreground.map(to_color32) != Some(t));
            assert_eq!(
                v.code,
                egui::style::CodeVisuals {
                    bg_color: fill_or(code, "rich_text.code.fill", oc.bg_color),
                    stroke: egui::Stroke::new(
                        length_or(stroke_width_of(code), oc.stroke.width),
                        line.unwrap_or(oc.stroke.color),
                    ),
                    text_color: text,
                    corner_radius: radius_of(code)
                        .map_or(oc.corner_radius, |v| to_corner_radius(oc.corner_radius, v)),
                    margin: to_margin(oc.margin, padding_of(code)),
                },
                "{preset:?}: inline code's box as the theme states it, else egui's own"
            );

            // both state a straight coverage; the other text options are egui's own
            let mut options = own.visuals.text_options;
            options.color_transfer_function = egui::epaint::FontColorTransferFunction::Gamma(1.0);
            assert_eq!(v.text_options, options, "{preset:?}");

            // untouched: egui's own (§3.4)
            assert_eq!(v.dark_mode, own.visuals.dark_mode);
            assert_eq!(v.grid, own.visuals.grid);
            assert_eq!(v.table, own.visuals.table);
            assert_eq!(s.hover_highlight, own.hover_highlight);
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
                s.interaction.tooltip_grace_time,
                r.timings
                    .tooltip_reshow_ms
                    .map_or(own.interaction.tooltip_grace_time, |ms| ms as f32 / 1000.0),
                "{preset:?}: timings.tooltip_reshow_ms in seconds, else egui's own"
            );
            assert_eq!(
                egui::style::Interaction {
                    tooltip_delay: own.interaction.tooltip_delay,
                    tooltip_grace_time: own.interaction.tooltip_grace_time,
                    ..s.interaction.clone()
                },
                own.interaction,
                "every other Interaction field is egui's own"
            );
            assert_eq!(
                s.animation_time,
                r.motion_tokens
                    .fast
                    .map_or(own.animation_time, |t| t.duration_ms as f32 / 1000.0),
                "{preset:?}: motion_tokens.fast in seconds, else egui's own"
            );
            assert_eq!(s.override_font_id, None);
            assert_eq!(v.override_text_color, None);
        }
        Ok(())
    }

    /// egui paints the scroll-bar groove from `extreme_bg_color`, at the three
    /// `*_background_opacity` when floating and at 1 when solid (egui 0.38.0 `style/scroll.rs`
    /// `ScrollStyle`; `containers/scroll_area.rs`, the bar's `background_opacity` block). An
    /// overlay bar whose stated track is fully transparent has no groove: the opacities are 0 and
    /// the slot takes the input background, egui's own meaning of it ("e.g. TextEdit background",
    /// `style/visuals.rs`, `Visuals::light` and `Visuals::dark`). A solid bar's
    /// transparent track (windows-11, kde-breeze) and an opaque one (material-3) stay in the slot.
    /// Inline code (backlog 5481): kde-breeze states `rich_text.code` with no fill, no line and
    /// no padding at its sides, its label in Text (kde-more.md K192, K746), so code is its text
    /// alone on the ground, in the colour of the `Ui` it stands in; adwaita states neither part,
    /// so egui's own `CodeVisuals` boxes it; a code colour that is not the window's text is
    /// written.
    #[test]
    fn inline_code_is_boxed_as_rich_text_states_it() -> TestResult {
        for scheme in [egui::Theme::Light, egui::Theme::Dark] {
            let own = scheme.default_style().visuals.code;
            let (s, notes) = build(scheme, &resolved(Preset::KdeBreeze, scheme), None);
            assert!(unknown(Preset::KdeBreeze, &notes).is_empty(), "{notes:?}");
            let code = &s.visuals.code;
            let clear = egui::Color32::TRANSPARENT;
            assert_eq!(
                (code.bg_color, code.stroke.color, code.text_color),
                (clear, clear, None),
                "{scheme:?}: kde-breeze"
            );
            assert_eq!(
                (code.margin.left, code.margin.right),
                (0, 0),
                "{scheme:?}: kde-breeze's sides"
            );
            assert_ne!(own.bg_color, clear, "{scheme:?}: egui's own boxes code");
            assert_ne!(own.margin.left, 0, "{scheme:?}: egui's own side margin");
            let adwaita = resolved(Preset::Adwaita, scheme);
            assert!(
                adwaita.rich_text.code.stated.is_empty(),
                "adwaita states none"
            );
            let (s, _) = build(scheme, &adwaita, None);
            assert_eq!(s.visuals.code, own, "{scheme:?}: adwaita");
            let mut r = resolved(Preset::KdeBreeze, scheme);
            let label = &mut r.rich_text.code_label;
            label.color = r.colors.link;
            label.stated |= TextStated::COLOR;
            let (s, _) = build(scheme, &r, None);
            assert_eq!(
                s.visuals.code.text_color,
                Some(to_color32(r.colors.link)),
                "{scheme:?}: a colour of its own"
            );
        }
        Ok(())
    }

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
            (Preset::MacosGoldenGate, egui::Theme::Light),
        ] {
            let r = resolved(preset, scheme);
            assert!(r.scrollbar.overlay_mode, "{preset:?}: an overlay bar");
            assert_eq!(
                track(&r)?.map(|c| c.a()),
                Some(0),
                "{preset:?}: a clear track"
            );
            let (s, notes) = build(scheme, &r, None);
            assert!(unknown(preset, &notes).is_empty(), "{preset:?}: {notes:?}");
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
            (Preset::KdeBreeze, egui::Theme::Dark),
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
        // windows-11's bars are overlay ones (windows.md D16), its clear track no groove either
        let r = resolved(Preset::Windows11, egui::Theme::Light);
        assert!(
            r.scrollbar.overlay_mode && track(&r)?.is_some_and(|c| c.a() == 0),
            "windows-11 states a clear track in overlay mode"
        );
        let (s, _) = build(egui::Theme::Light, &r, None);
        assert_eq!(
            Some(s.visuals.extreme_bg_color),
            fill_of(&r.input.field(WidgetState::NONE), "input.field(NONE).fill")?,
            "windows-11"
        );
        assert_eq!(opacities(&s), [0.0; 3], "windows-11");
        // a clear track in solid mode keeps the slot: kde-breeze, witnessed above
        let r = resolved(Preset::KdeBreeze, egui::Theme::Light);
        assert!(
            !r.scrollbar.overlay_mode && track(&r)?.is_some_and(|c| c.a() == 0),
            "kde-breeze states its transparent track in solid mode"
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
            assert!(unknown(preset, &notes).is_empty(), "{preset:?}: {notes:?}");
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

        // every bundled preset states a blink, so it is taken out here
        let mut r = resolved(Preset::Ios13, egui::Theme::Dark);
        (r.caret.blink_on_ms, r.caret.blink_off_ms) = (None, None);
        let (s, notes) = build(egui::Theme::Dark, &r, None);
        assert_eq!(
            blink_of(&s),
            blink_of(&egui::Theme::Dark.default_style()),
            "no blink stated"
        );
        assert!(notes.is_empty(), "no blink stated: {notes:?}");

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

    /// 0.8.3 (S §3.1, the text line): a body that states its line box gets it as it is, the
    /// multiplier left aside: kde-breeze's 18 at 13 px, less the row; a stated line that is not
    /// finite is reported and adds nothing.
    #[test]
    fn a_stated_body_line_is_the_line_box_as_it_is() {
        let mut r = resolved(Preset::KdeBreeze, egui::Theme::Light);
        let body = &r.typography.body;
        assert!(body.stated.contains(TextStated::LINE_HEIGHT));
        assert_eq!((body.size_px, body.line_height), (13.0, 18.0));
        let row = 15.25;
        let (s, _) = build(egui::Theme::Light, &r, Some(row));
        assert_eq!(s.spacing.extra_text_line_spacing, 18.0 - row);
        r.typography.line_height_multiplier = 3.0;
        let (s, _) = build(egui::Theme::Light, &r, Some(row));
        assert_eq!(s.spacing.extra_text_line_spacing, 18.0 - row);
        r.typography.body.line_height = f32::NAN;
        let (s, notes) = build(egui::Theme::Light, &r, Some(row));
        assert_eq!(s.spacing.extra_text_line_spacing, 0.0);
        assert!(notes.contains(&Note::ValueSanitised {
            path: "typography.body.line_height"
        }));
    }

    /// The body's stated line moves no other preset's spacing: where one states it, it is the
    /// multiplier times the size to a ten-thousandth, as before.
    #[test]
    fn no_other_presets_line_spacing_moves() {
        for &preset in Preset::ALL {
            if preset == Preset::KdeBreeze {
                continue;
            }
            for scheme in [egui::Theme::Light, egui::Theme::Dark] {
                let r = resolved(preset, scheme);
                let t = &r.typography;
                let row = t.body.size_px;
                let (s, _) = build(scheme, &r, Some(row));
                let before = line_spacing(t.line_height_multiplier, t.body.size_px, Some(row));
                assert!(
                    (s.spacing.extra_text_line_spacing - before).abs() < 1.0e-4,
                    "{preset:?} {scheme:?}: {} against {before}",
                    s.spacing.extra_text_line_spacing
                );
            }
        }
    }

    /// §6.15: the delta between the theme's line box and the row, floored at egui's 0.0, for a
    /// body that states no line box of its own.
    #[test]
    fn line_spacing_is_the_theme_line_box_less_the_row() {
        let mut r = resolved(Preset::Adwaita, egui::Theme::Light);
        r.typography.body.stated = r.typography.body.stated.difference(TextStated::LINE_HEIGHT);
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
