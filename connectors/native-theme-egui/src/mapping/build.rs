//! The 0.8.0 model's reads for the mapping's shared builders (`crate::style`): each source
//! the 0.7.2 path fills from its fields, filled here at the homes the table of homes
//! (`native-theme/tests/next_homes.toml`, removed at the 0.8.0 cut) named, by the query its
//! row names. A value the
//! theme states nothing for is `None`, and the builder leaves egui's own there (0.8.0 spec §10,
//! rule 0); a place a note names is the home's.

use native_theme::{
    ButtonQuery, CheckboxWidget, Color, CornerRadius, Direction, FocusIndicator, FocusKind,
    FocusTrigger, IconStated, IconStyle, ListKind, ListQuery, ListVariant, Orientation, Paint,
    PartStated, PartStyle, Preset, ResolvedTheme, Stroke, StyleQuery, TabQuery, TabWidget,
    TextStated, TextStyle, Timing, ToolsAreaPlacement, WidgetState, WindowState,
};

use super::{Mapped, Unmapped, padding_of, radius_of, reads, stroke_width_of};
use crate::Note;
use crate::convert::Rgba;
use crate::plugin::FocusRingSource;
use crate::style::base::{
    BaseSource, ButtonStates, CodeSource, CompositionLine, DropShadow, Read, Sides,
};
use crate::style::cells::{
    ButtonCell, Capsule, CellSource, CheckboxCell, ComboBoxCell, ComboBoxListCell, DialogCell,
    ExpanderCell, FrameLine, HoverFade, InputCell, ListCell, MarkRoom, MenuCell, Outline,
    PanelCell, PanelEdge, ProgressBarCell, RowLook, ScrollbarCell, SegmentedControlCell,
    SeparatorCell, SidebarCell, SliderCell, SpinnerCell, SplitterCell, SwitchCell, TabCell, Text,
    ToolbarCell,
};
use crate::style::frames::{FrameSource, SurfaceSource};
use crate::style::line::LineAlign;
use crate::style::states::{Edge, StateLine};
use crate::style::variants::{
    CheckedBox, Disabled, DisabledTabs, DropZone, FlatButton, MarkedBox, MixedBox, PrimaryDisabled,
    VariantSource,
};
use crate::style::{Sources, push_note};

/// A colour of the model at egui's precision ([`Rgba::from`]): its 8-bit sRGB channels with
/// straight alpha.
pub(crate) fn rgba(c: Color) -> Rgba {
    Rgba::from(c)
}

/// A part's fill, where stated ([`reads::fill`]); `None` and a [`Note::Unmapped`] at `home`
/// where it is stated as layers without one, a radial gradient's, which have no single colour
/// for egui to paint (0.8.0 spec §10, rule 4): the builder leaves egui's own there.
pub(crate) fn fill(part: &PartStyle, home: &'static str, notes: &mut Vec<Note>) -> Option<Rgba> {
    let fill = reads::fill(part);
    if fill.is_none() && part.stated.contains(PartStated::FILL) {
        push_note(notes, Note::Unmapped { path: home });
    }
    fill.map(rgba)
}

/// [`fill`] where a rule states it for the queried state (its `from_state` bit; the rule is for
/// some flag of the query, not a given one: 0.8.0 spec §2, `from_state`).
pub(crate) fn state_fill(
    part: &PartStyle,
    home: &'static str,
    notes: &mut Vec<Note>,
) -> Option<Rgba> {
    part.from_state
        .contains(PartStated::FILL)
        .then(|| fill(part, home, notes))
        .flatten()
}

/// Whether the theme states the property `bit` for a flag of a part drawn at a state holding it
/// with other flags (0.8.0 spec §2, `from_state`, the two queries): `alone`, the part queried with
/// the flag as its only state flag, or `own`, the part's own query asking the flag, has the bit.
fn stated_for(alone: &PartStyle, own: &PartStyle, bit: PartStated) -> bool {
    alone.from_state.contains(bit) || own.from_state.contains(bit)
}

/// [`stated_for`] of an icon.
fn icon_stated_for(alone: &IconStyle, own: &IconStyle, bit: IconStated) -> bool {
    alone.from_state.contains(bit) || own.from_state.contains(bit)
}

/// [`stated_for`] of a text.
fn text_stated_for(alone: &TextStyle, own: &TextStyle, bit: TextStated) -> bool {
    alone.from_state.contains(bit) || own.from_state.contains(bit)
}

/// [`fill`] with the home a note names it by.
fn fill_at(part: &PartStyle, home: &'static str, notes: &mut Vec<Note>) -> Read<Rgba> {
    fill(part, home, notes).map(|c| (c, home))
}

/// [`state_fill`] with the home a note names it by.
fn state_fill_at(part: &PartStyle, home: &'static str, notes: &mut Vec<Note>) -> Read<Rgba> {
    state_fill(part, home, notes).map(|c| (c, home))
}

/// A [`Note::Unmapped`] at `home` where `part` states corners egui cannot draw as the one
/// radius it rounds a widget by: radii that differ corner by corner, or concentric ones (0.8.0 spec
/// §10, rule 2). egui's own radius stays, as [`radius_of`] gives none.
pub(crate) fn meet_corners(part: &PartStyle, home: &'static str, notes: &mut Vec<Note>) {
    if !part.stated.contains(PartStated::CORNERS) {
        return;
    }
    let unmapped = match part.corners.radius {
        CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        } => [top_right, bottom_right, bottom_left]
            .iter()
            .any(|r| *r != top_left),
        CornerRadius::Concentric { .. } => true,
        _ => false,
    };
    if unmapped {
        push_note(notes, Note::Unmapped { path: home });
    }
}

/// A [`Note::Unmapped`] at `home` where `part` states a stroke per side that
/// [`Stroke::prevailing`] does not reduce, which egui cannot draw as the one `egui::Stroke` it
/// outlines a widget by (0.8.0 spec §10, rule 2). egui's own outline stays, as [`line()`] and
/// [`stroke_width_of`] give none.
fn meet_stroke(part: &PartStyle, home: &'static str, notes: &mut Vec<Note>) {
    if part.stated.contains(PartStated::STROKE)
        && matches!(part.stroke.prevailing(), Stroke::Complex(_))
    {
        push_note(notes, Note::Unmapped { path: home });
    }
}

/// [`radius_of`] with its home, `home` noted where egui cannot draw the corners
/// ([`meet_corners`]).
fn radius_at(part: &PartStyle, home: &'static str, notes: &mut Vec<Note>) -> Read<f32> {
    meet_corners(part, home, notes);
    radius_of(part).map(|v| (v, home))
}

/// A part's stroke colour, where stated as one stroke of one colour in an alignment the
/// connector knows.
pub(crate) fn line(part: &PartStyle) -> Option<Rgba> {
    match &part.stroke.prevailing() {
        Stroke::Uniform { align, .. } if LineAlign::of(*align).is_some() => {
            reads::stroke(part).map(rgba)
        }
        _ => None,
    }
}

/// The border a rule states for the queried state (its `from_state` bit), as [`line_of`] reads
/// it; `None` where no rule states the stroke.
pub(crate) fn state_line(
    part: &PartStyle,
    home: &'static str,
    notes: &mut Vec<Note>,
) -> Option<StateLine> {
    part.from_state
        .contains(PartStated::STROKE)
        .then(|| line_of(part, home, notes))
}

/// The pressed border of a box, drawn with the pointer over it: the one a rule states for
/// `PRESSED` or for `HOVER` of the box at `own`, a query of both flags ([`line_of`]), by the two
/// queries ([`stated_for`]): the flag alone, or `own` asking it; `None` where no rule states
/// either.
fn pressed_line(
    indicator: impl Fn(StyleQuery) -> PartStyle,
    own: WidgetState,
    home: &'static str,
    notes: &mut Vec<Note>,
) -> Option<StateLine> {
    let query = StyleQuery::new(own);
    [WidgetState::PRESSED, WidgetState::HOVER]
        .iter()
        .any(|flag| {
            let asked = indicator(query.asking(*flag));
            stated_for(
                &indicator(StyleQuery::new(*flag)),
                &asked,
                PartStated::STROKE,
            )
        })
        .then(|| line_of(&indicator(query), home, notes))
}

/// A part's border as a state's: its colour as [`line()`] reads it, transparent for a stroke
/// stated as none (0.8.0 spec §10, rule 2), and its width, with `home`, the width's, noted where
/// stated per side and not reduced ([`meet_stroke`]).
fn line_of(part: &PartStyle, home: &'static str, notes: &mut Vec<Note>) -> StateLine {
    meet_stroke(part, home, notes);
    let color = match part.stroke.prevailing() {
        Stroke::None if part.stated.contains(PartStated::STROKE) => Some(rgba(Color::TRANSPARENT)),
        _ => line(part),
    };
    StateLine {
        color,
        width: stroke_width_of(part).map(|w| (w, home)),
    }
}

/// [`line()`] where a rule states it for the queried state (its `from_state` bit), `home`
/// noted where stated per side and not reduced ([`meet_stroke`]).
fn state_line_color(part: &PartStyle, home: &'static str, notes: &mut Vec<Note>) -> Option<Rgba> {
    part.from_state
        .contains(PartStated::STROKE)
        .then(|| {
            meet_stroke(part, home, notes);
            line(part)
        })
        .flatten()
}

/// A part's outline as the builders take it, and where its stroke lies (`Outside` for one
/// the theme states none of, or states as none, which composites nothing).
pub(crate) fn edge(part: &PartStyle) -> (Edge, LineAlign) {
    let align = match &part.stroke.prevailing() {
        Stroke::Uniform { align, .. } => LineAlign::of(*align),
        _ => None,
    };
    (
        Edge {
            color: line(part),
            width: stroke_width_of(part),
            radius: radius_of(part),
        },
        align.unwrap_or(LineAlign::Outside),
    )
}

/// [`edge()`], its corners' and its stroke width's homes `paths` noted where egui cannot draw
/// them ([`meet_corners`], [`meet_stroke`]).
fn edge_at(part: &PartStyle, paths: [&'static str; 2], notes: &mut Vec<Note>) -> (Edge, LineAlign) {
    let [corners, width] = paths;
    meet_corners(part, corners, notes);
    meet_stroke(part, width, notes);
    edge(part)
}

/// A text style's colour, where stated.
pub(crate) fn text_color(text: &TextStyle) -> Option<Rgba> {
    reads::text(text).map(rgba)
}

/// [`text_color`] where a rule states it for the queried state ([`reads::state_text`]).
pub(crate) fn state_text_color(text: &TextStyle) -> Option<Rgba> {
    reads::state_text(text).map(rgba)
}

/// A text style's size in logical pixels, where stated, with its home.
fn size(text: &TextStyle, home: &'static str) -> Read<f32> {
    text.stated
        .contains(TextStated::SIZE_PX)
        .then_some((text.size_px, home))
}

/// A part's padding with the homes of its four sides, `<part>.padding.<side>`.
fn sides(part: &PartStyle, paths: [&'static str; 4]) -> Sides {
    Sides {
        values: padding_of(part),
        paths,
    }
}

/// A part's margin and padding together, each side where either is stated, with `paths`, the
/// padding's homes; `None` where no side states one.
fn outer_sides(part: &PartStyle, paths: [&'static str; 4]) -> Option<Sides> {
    let margin = |bit: PartStated, v: f32| part.stated.contains(bit).then_some(v);
    let m = &part.margin;
    let [top, right, bottom, left] = padding_of(part);
    let both = |margin: Option<f32>, padding: Option<f32>| {
        margin.into_iter().chain(padding).reduce(|a, b| a + b)
    };
    let values = [
        both(margin(PartStated::MARGIN_TOP, m.top), top),
        both(margin(PartStated::MARGIN_RIGHT, m.right), right),
        both(margin(PartStated::MARGIN_BOTTOM, m.bottom), bottom),
        both(margin(PartStated::MARGIN_LEFT, m.left), left),
    ];
    values
        .iter()
        .any(Option::is_some)
        .then_some(Sides { values, paths })
}

/// A part's padding above and below, each with its home, where stated.
fn row_padding(part: &PartStyle, [top, bottom]: [&'static str; 2]) -> [Read<f32>; 2] {
    let [above, _, below, _] = padding_of(part);
    [above.map(|v| (v, top)), below.map(|v| (v, bottom))]
}

/// Whether a part is drawn with a shadow: unless the theme states it has none (0.8.0 spec §5,
/// `0.7.2`'s `border.shadow_enabled`: `false` is `SHADOWS` stated with no layer), or none egui
/// draws (only inset layers).
fn shadowed(part: &PartStyle) -> bool {
    !part.stated.contains(PartStated::SHADOWS) || drop_shadow(part, "").is_some()
}

/// A part's primary drop shadow layer, its first outset one (0.8.0 spec §10, rule 2), where the
/// theme states its shadows, with `home`, the shadows'.
pub(crate) fn drop_shadow(part: &PartStyle, home: &'static str) -> Option<DropShadow> {
    if !part.stated.contains(PartStated::SHADOWS) {
        return None;
    }
    let layer = part.shadows.as_deref()?.iter().find(|layer| !layer.inset)?;
    Some(DropShadow {
        offset: [layer.offset_x, layer.offset_y],
        blur: layer.blur,
        spread: layer.spread,
        color: rgba(layer.color),
        home,
    })
}

/// `text` in its bold face (CSS Fonts 4, `font-weight: bold`), which a calendar draws its days'
/// names and today in.
fn bold(mut text: TextStyle) -> TextStyle {
    text.weight = 700;
    text.stated = text.stated.union(TextStated::WEIGHT);
    text
}

/// Every text style of `r` this crate or the widgets crate draws text in (the 0.8.3 spec, E2),
/// each with the home of its size where the base style or a cell reads that size, and the chain
/// its family replaces: the base's five slots, every size the cells read, and the texts of
/// [`crate::ThemeAtlas::window_title_bar_font`], [`crate::ThemeAtlas::list_header_font`],
/// [`crate::ThemeAtlas::text_role_font`], the menu's shortcut and heading, the switch's
/// label, the group box's title, a selected section's title, and the calendar's title and bold
/// days. Only
/// `typography.monospace` replaces the `Monospace` chain.
pub(crate) fn font_texts(r: &ResolvedTheme) -> Vec<(&'static str, TextStyle, crate::fonts::Chain)> {
    use crate::fonts::Chain::{Monospace, Proportional};
    let t = &r.typography;
    let none = WidgetState::NONE;
    let over = |s: Option<&TextStyle>| t.over_body(s);
    vec![
        (
            "typography.caption.size_px",
            over(t.caption.as_ref()),
            Proportional,
        ),
        ("typography.body.size_px", t.body.clone(), Proportional),
        (
            "typography.monospace.size_px",
            t.monospace.clone(),
            Monospace,
        ),
        (
            "typography.headline.size_px",
            over(t.headline.as_ref()),
            Proportional,
        ),
        (
            "typography.title1.size_px",
            over(t.title1.as_ref()),
            Proportional,
        ),
        (
            "typography.display.size_px",
            over(t.display.as_ref()),
            Proportional,
        ),
        (
            "button.label(NONE).size_px",
            r.button.label(none),
            Proportional,
        ),
        (
            "menu.item_label(NONE).size_px",
            r.menu.item_label(none),
            Proportional,
        ),
        (
            "menu.shortcut(NONE).size_px",
            r.menu.shortcut(none),
            Proportional,
        ),
        (
            "menu.section_label.size_px",
            r.menu.section_label.clone(),
            Proportional,
        ),
        ("input.text(NONE).size_px", r.input.text(none), Proportional),
        (
            "checkbox.label(NONE).size_px",
            r.checkbox.label(none),
            Proportional,
        ),
        ("tooltip.text.size_px", r.tooltip.text.clone(), Proportional),
        ("popover.text.size_px", r.popover.text.clone(), Proportional),
        ("dialog.body.size_px", r.dialog.body.clone(), Proportional),
        ("dialog.title.size_px", r.dialog.title.clone(), Proportional),
        ("tab.label(NONE).size_px", r.tab.label(none), Proportional),
        (
            "sidebar.item_label(NONE).size_px",
            r.sidebar.item_label(none),
            Proportional,
        ),
        (
            "toolbar.button_label(NONE).size_px",
            r.toolbar.button_label(none),
            Proportional,
        ),
        (
            "status_bar.label.size_px",
            r.status_bar.label.clone(),
            Proportional,
        ),
        (
            "list.item_label(NONE).size_px",
            r.list.item_label(none),
            Proportional,
        ),
        (
            "list.header_label(NONE).size_px",
            r.list.header_label(none),
            Proportional,
        ),
        (
            // a home of its own: the title of a section that holds a selected cell, in its own
            // weight (kde-more.md K248)
            "list.header_label(SELECTED).size_px",
            r.list.header_label(WidgetState::SELECTED),
            Proportional,
        ),
        (
            "combo_box.label(NONE).size_px",
            r.combo_box.label(none),
            Proportional,
        ),
        (
            "segmented_control.label(NONE).size_px",
            r.segmented_control.label(none),
            Proportional,
        ),
        (
            "expander.header_label(NONE).size_px",
            r.expander.header_label(none),
            Proportional,
        ),
        ("link.label(NONE).size_px", r.link.label(none), Proportional),
        (
            "switch.label(NONE).size_px",
            r.switch.label(none),
            Proportional,
        ),
        (
            "window.title(normal).size_px",
            r.window.title(WindowState::default()),
            Proportional,
        ),
        (
            "group_box.title(NONE).size_px",
            r.group_box.title(none),
            Proportional,
        ),
        (
            "calendar.title.size_px",
            r.calendar.title.clone(),
            Proportional,
        ),
        (
            // a home of its own, so that the row's own text keeps its family
            "list.item_label(NONE).size_px, bold",
            bold(r.list.item_label(none)),
            Proportional,
        ),
    ]
}

/// The distance between an upright scroll bar's thumb and the view's edge at `query`, with its
/// home ([`crate::scroll::edge_margin`]).
fn thumb_margin(r: &ResolvedTheme, query: StyleQuery) -> Read<f32> {
    let direction = r.context.direction;
    let thumb = r.scrollbar.thumb(query);
    let margin = crate::scroll::edge_margin(&thumb, Orientation::Vertical, direction)?;
    let rtl = direction == Direction::Rtl;
    let home = match (rtl, query.state == WidgetState::NONE) {
        (false, true) => "scrollbar.thumb(NONE; orientation=Vertical).margin.right",
        (true, true) => "scrollbar.thumb(NONE; orientation=Vertical).margin.left",
        (false, false) => "scrollbar.thumb(HOVER|HOVER_WITHIN; orientation=Vertical).margin.right",
        (true, false) => "scrollbar.thumb(HOVER|HOVER_WITHIN; orientation=Vertical).margin.left",
    };
    Some((margin, home))
}

/// [`BaseSource`] of the 0.8.0 model. The scroll bar's thumb at rest is the handle of a view
/// without the focus, where 0.7.2's `scrollbar.thumb_color` lives on kde-breeze; a theme with
/// no rule for that state returns its plain thumb there. A caption or headline style is laid
/// over the body (`Typography::over_body`); one the typography does not define is the body's
/// (the table's `home_fallback`).
pub(crate) fn base_source(r: &ResolvedTheme, notes: &mut Vec<Note>) -> BaseSource {
    let c = &r.colors;
    let t = &r.typography;
    let b = &r.button;
    let rest = b.body(WidgetState::NONE);
    let sb = &r.scrollbar;
    let vertical = StyleQuery::new(WidgetState::NONE).orientation(Orientation::Vertical);
    let pointed = StyleQuery::new(WidgetState::HOVER | WidgetState::HOVER_WITHIN)
        .orientation(Orientation::Vertical);
    let horizontal = StyleQuery::new(WidgetState::NONE).orientation(Orientation::Horizontal);
    let frame = r.window.frame(WindowState::default());
    let menu_panel = r.menu.panel(WidgetState::NONE);
    let field_text = r.input.text(WidgetState::NONE);
    note_unchained(r, notes);
    note_drag_distance(r, notes);
    note_double_click_distance(r, notes);
    BaseSource {
        sizes: [
            size(
                &t.over_body(t.caption.as_ref()),
                "typography.caption.size_px",
            ),
            size(&t.body, "typography.body.size_px"),
            size(&t.monospace, "typography.monospace.size_px"),
            size(&b.label(WidgetState::NONE), "button.label(NONE).size_px"),
            size(
                &t.over_body(t.headline.as_ref()),
                "typography.headline.size_px",
            ),
        ],
        window_fill: c
            .window
            .background
            .map(|v| (rgba(v), "colors.window.background")),
        text: c.window.foreground.map(rgba),
        muted: c.window.foreground_muted.map(rgba),
        shadow: Some(rgba(c.shadow)),
        link: Some(rgba(c.link)),
        selection: Some(rgba(c.selection.background)),
        selection_text: Some(rgba(c.selection.foreground)),
        danger: Some(rgba(c.error.fill)),
        warning: Some(rgba(c.warning.fill)),
        border: Edge {
            color: c.window.border.map(rgba),
            width: Some(r.layout.border_width),
            radius: Some(r.layout.corner_radius),
        },
        border_paths: ["layout.corner_radius", "layout.border_width"],
        radius_lg: Some((r.layout.corner_radius_lg, "layout.corner_radius_lg")),
        disabled_opacity: Some((c.disabled_opacity, "colors.disabled_opacity")),
        menu_fill: fill(&menu_panel, "menu.panel(NONE).fill", notes),
        overlay_scrollbar: sb.overlay_mode,
        overscroll: r.layout.overscroll,
        scroll_edge_fade: r.layout.scroll_edge_fade,
        track: fill(
            &sb.track(WidgetState::NONE),
            "scrollbar.track(NONE).fill",
            notes,
        ),
        input_fill: fill(
            &r.input.field(WidgetState::NONE),
            "input.field(NONE).fill",
            notes,
        ),
        alternate_row: fill(
            &r.list
                .row(ListQuery::new(WidgetState::NONE).alternate(true)),
            "list.row(NONE; alternate=true).fill",
            notes,
        ),
        caret: Some(rgba(c.caret)),
        caret_width: r.caret.width.map(|w| (w, "caret.width")),
        hinting: t.rendering.hinting,
        coverage: t.rendering.coverage,
        composition: t.composition_underline.as_ref().map(|d| CompositionLine {
            kind: d.kind,
            color: d.color.map(rgba),
            thickness: d.thickness,
        }),
        input_text: text_color(&field_text),
        input_size: size(&field_text, "input.text(NONE).size_px"),
        blink_on_ms: r.caret.blink_on_ms,
        blink_off_ms: r.caret.blink_off_ms,
        window_radius: radius_at(&frame, "window.frame(normal).corners", notes),
        window_padding: sides(
            &frame,
            [
                "window.frame(normal).padding.top",
                "window.frame(normal).padding.right",
                "window.frame(normal).padding.bottom",
                "window.frame(normal).padding.left",
            ],
        ),
        min_height: rest.min_size[1].map(|v| (v, "button.body(NONE).min_size[1]")),
        button_padding: sides(
            &rest,
            [
                "button.body(NONE).padding.top",
                "button.body(NONE).padding.right",
                "button.body(NONE).padding.bottom",
                "button.body(NONE).padding.left",
            ],
        ),
        indicator_width: r.checkbox.indicator(WidgetState::NONE).min_size[0]
            .map(|v| (v, "checkbox.indicator(NONE).min_size[0]")),
        label_gap: Some((r.checkbox.label_gap, "checkbox.label_gap")),
        rail_height: r.slider.track(horizontal).min_size[1]
            .map(|v| (v, "slider.track(NONE; orientation=Horizontal).min_size[1]")),
        combo_width: r.combo_box.field(WidgetState::NONE).min_size[0]
            .map(|v| (v, "combo_box.field(NONE).min_size[0]")),
        tooltip_width: r.tooltip.panel.max_size[0].map(|v| (v, "tooltip.panel.max_size[0]")),
        min_thumb: Some((sb.min_thumb_length, "scrollbar.min_thumb_length")),
        widget_gap: r.layout.widget_gap,
        // the theme's milliseconds as egui's seconds (`egui/src/style.rs:928`)
        tooltip_delay: r
            .timings
            .tooltip_show_ms
            .map(|ms| (f64::from(ms) / 1000.0) as f32),
        tooltip_grace: r
            .timings
            .tooltip_reshow_ms
            .map(|ms| (f64::from(ms) / 1000.0) as f32),
        animation_time: r
            .motion_tokens
            .fast
            .map(|fast| (f64::from(fast.duration_ms) / 1000.0) as f32),
        button: button_states(r, notes),
        thumb: thumb(r, notes),
        title_bar_fill: fill(
            &r.window.title_bar(WindowState::default()),
            "window.title_bar(normal).fill",
            notes,
        ),
        line_height: Some((
            t.line_height_multiplier,
            "typography.line_height_multiplier",
        )),
        body_line: t
            .body
            .stated
            .contains(TextStated::LINE_HEIGHT)
            .then_some((t.body.line_height, "typography.body.line_height")),
        groove_width: sb.track(vertical).min_size[0]
            .map(|v| (v, "scrollbar.track(NONE; orientation=Vertical).min_size[0]")),
        thumb_width: sb.thumb(vertical).min_size[0]
            .map(|v| (v, "scrollbar.thumb(NONE; orientation=Vertical).min_size[0]")),
        widened_bar: sb.track(pointed).min_size[0]
            .zip(sb.thumb(pointed).min_size[0])
            .map(|(groove, thumb)| {
                [
                    (
                        groove,
                        "scrollbar.track(HOVER|HOVER_WITHIN; orientation=Vertical).min_size[0]",
                    ),
                    (
                        thumb,
                        "scrollbar.thumb(HOVER|HOVER_WITHIN; orientation=Vertical).min_size[0]",
                    ),
                ]
            }),
        thumb_margin: thumb_margin(r, if sb.overlay_mode { pointed } else { vertical }),
        window_shadow: shadowed(&frame),
        popup_shadow: r.layout.shadow_enabled,
        window_drop: drop_shadow(&frame, "window.frame(normal).shadows"),
        // egui's menus and popups: the menu's panel where it states its shadows (0.8.0 spec §5,
        // notes to the table, the menu's popup frame), else the popover's
        popup_drop: if menu_panel.stated.contains(PartStated::SHADOWS) {
            drop_shadow(&menu_panel, "menu.panel(NONE).shadows")
        } else {
            drop_shadow(&r.popover.panel, "popover.panel.shadows")
        },
        code: code_source(r, notes),
    }
}

/// Inline code's box and colour as the base style takes them (`rich_text.code`,
/// `rich_text.code_label`): the label's colour only where it is not the window's text.
fn code_source(r: &ResolvedTheme, notes: &mut Vec<Note>) -> CodeSource {
    let code = &r.rich_text.code;
    CodeSource {
        fill: fill(code, "rich_text.code.fill", notes),
        line: line_of(code, "rich_text.code.stroke.width", notes),
        radius: radius_at(code, "rich_text.code.corners", notes),
        padding: sides(
            code,
            [
                "rich_text.code.padding.top",
                "rich_text.code.padding.right",
                "rich_text.code.padding.bottom",
                "rich_text.code.padding.left",
            ],
        ),
        text: text_color(&r.rich_text.code_label)
            .filter(|&own| r.colors.window.foreground.map(rgba) != Some(own)),
    }
}

/// The button's states the base style and the Button cell take.
fn button_states(r: &ResolvedTheme, notes: &mut Vec<Note>) -> ButtonStates {
    let b = &r.button;
    let rest = b.body(WidgetState::NONE);
    let hover = b.body(WidgetState::HOVER);
    let pressed = b.body(WidgetState::PRESSED);
    let border_paths = [
        "button.body(NONE).corners",
        "button.body(NONE).stroke.width",
    ];
    let (border, align) = edge_at(&rest, border_paths, notes);
    ButtonStates {
        fill: [
            fill_at(&rest, "button.body(NONE).fill", notes),
            state_fill_at(&hover, "button.body(HOVER).fill", notes),
            state_fill_at(&pressed, "button.body(PRESSED).fill", notes),
        ],
        label: [
            text_color(&b.label(WidgetState::NONE)),
            state_text_color(&b.label(WidgetState::HOVER)),
        ],
        border,
        border_paths,
        align,
        // egui's `active` is press and keyboard focus alike: the pressed border, a keyboard
        // focus being the install plugin's ring
        state_border: [
            state_line(&hover, "button.body(HOVER).stroke.width", notes),
            state_line(&pressed, "button.body(PRESSED).stroke.width", notes),
        ],
    }
}

/// The flat button's states, `button.body(<state>; variant=Flat)` and its label, each where a
/// rule states it for the state (a rule that names no variant is the flat button's too, 0.8.0
/// spec §3, `VariantMatcher`): the fill and the label of `HOVER` and `PRESSED`, the hovered border, and
/// the `PRESSED` one, a keyboard focus being the install plugin's ring, as [`button_states`] reads
/// the push button's. A flat button stated with no outline at rest has none in a state no rule
/// states one for.
pub(crate) fn flat_button(r: &ResolvedTheme, notes: &mut Vec<Note>) -> FlatButton {
    let b = &r.button;
    let flat = ButtonQuery::flat();
    let rest = b.body(flat);
    let none = (rest.stated.contains(PartStated::STROKE) && matches!(rest.stroke, Stroke::None))
        .then(|| line_of(&rest, "button.body(NONE; variant=Flat).stroke.width", notes));
    let at = |state: WidgetState| flat.with_state(state);
    let (hover, pressed) = (
        b.body(at(WidgetState::HOVER)),
        b.body(at(WidgetState::PRESSED)),
    );
    FlatButton {
        fill: [
            state_fill_at(&hover, "button.body(HOVER; variant=Flat).fill", notes),
            state_fill_at(&pressed, "button.body(PRESSED; variant=Flat).fill", notes),
        ],
        label: [
            state_text_color(&b.label(at(WidgetState::HOVER))),
            state_text_color(&b.label(at(WidgetState::PRESSED))),
        ],
        state_border: [
            state_line(
                &hover,
                "button.body(HOVER; variant=Flat).stroke.width",
                notes,
            )
            .or(none),
            state_line(
                &pressed,
                "button.body(PRESSED; variant=Flat).stroke.width",
                notes,
            )
            .or(none),
        ],
        align: edge(&rest).1,
    }
}

/// The reads of a drop zone ([`crate::drop_zone`]): the list's surface, `list.container`, and
/// under what may be dropped the fill a rule states for a row under it, `list.row(DROP_TARGET)`,
/// else the surface's, in `list.drop_indicator`'s line. A line the theme states none of is `None`.
pub(crate) fn drop_zone(r: &ResolvedTheme, notes: &mut Vec<Note>) -> DropZone {
    use WidgetState as S;
    let (surface, line) = (r.list.container(S::NONE), r.list.drop_indicator(S::NONE));
    let fill = fill_at(&surface, "list.container(NONE).fill", notes);
    let target = state_fill_at(
        &r.list.row(S::DROP_TARGET),
        "list.row(DROP_TARGET).fill",
        notes,
    );
    let mut stated = |part: &PartStyle, home: &'static str| {
        part.stated
            .contains(PartStated::STROKE)
            .then(|| (line_of(part, home, notes), edge(part).1))
    };
    DropZone {
        fill: [fill, target.or(fill)],
        line: [
            stated(&surface, "list.container(NONE).stroke.width"),
            stated(&line, "list.drop_indicator(NONE).stroke.width"),
        ],
    }
}

/// The scroll bar's thumb at rest (see [`base_source`]), hovered and pressed.
fn thumb(r: &ResolvedTheme, notes: &mut Vec<Note>) -> [Read<Rgba>; 3] {
    let sb = &r.scrollbar;
    [
        fill_at(
            &sb.thumb(WidgetState::UNFOCUSED_VIEW),
            "scrollbar.thumb(UNFOCUSED_VIEW).fill",
            notes,
        ),
        state_fill_at(
            &sb.thumb(WidgetState::HOVER),
            "scrollbar.thumb(HOVER).fill",
            notes,
        ),
        state_fill_at(
            &sb.thumb(WidgetState::PRESSED),
            "scrollbar.thumb(PRESSED).fill",
            notes,
        ),
    ]
}

/// The scroll bar thumb's corners (`scrollbar.thumb(NONE).corners`) as the one radius egui
/// rounds the thumb and its trough by ([`radius_of`]; a pill the largest radius egui's
/// `CornerRadius` holds, which epaint clamps to half the shape's shorter side, `epaint-0.37.0`
/// `src/rounded_rect.rs`, `RoundedRect::new`), noted where egui cannot draw them
/// ([`meet_corners`]), with its home ([`radius_at`]).
fn thumb_radius(thumb: &PartStyle, notes: &mut Vec<Note>) -> Read<f32> {
    radius_at(thumb, "scrollbar.thumb(NONE).corners", notes)
}

/// Whether the theme keeps the wheel in a view at its end (`layout.scroll_chaining`), which
/// egui's `ScrollArea` has no switch for.
fn note_unchained(r: &ResolvedTheme, notes: &mut Vec<Note>) {
    if r.layout.scroll_chaining == Some(false) {
        let path = "layout.scroll_chaining";
        push_note(notes, Note::Unmapped { path });
    }
}

/// A drag distance (`timings.drag_threshold_px`) that is negative or not finite, which the
/// install plugin does not set as egui's click distance (`plugin::drag_distance`): the
/// application's own stays.
fn note_drag_distance(r: &ResolvedTheme, notes: &mut Vec<Note>) {
    if r.timings
        .drag_threshold_px
        .is_some_and(|d| !(d.is_finite() && d >= 0.0))
    {
        let path = "timings.drag_threshold_px";
        push_note(notes, Note::ValueSanitised { path });
    }
}

/// A double-click distance (`timings.double_click_distance_px`) that is negative or not finite,
/// which the widgets crate's views do not pair presses by: they take egui's own rule, less than
/// `InputOptions::max_click_dist` as a straight line (`views::Presses`).
fn note_double_click_distance(r: &ResolvedTheme, notes: &mut Vec<Note>) {
    if r.timings
        .double_click_distance_px
        .is_some_and(|d| !(d.is_finite() && d >= 0.0))
    {
        let path = "timings.double_click_distance_px";
        push_note(notes, Note::ValueSanitised { path });
    }
}

/// The scroll bar thumb's transition (`scrollbar.thumb(NONE).transition`) as egui's highlight
/// takes it, for a `ScrollArea` the application shows itself: its curve only where egui's
/// `Easing` has the same one (`emath-0.38.0/src/easing.rs`), else egui's own stays, noted. At
/// once where the thumb states that it has no fades.
fn thumb_transition(thumb: &PartStyle, notes: &mut Vec<Note>) -> Option<HoverFade> {
    use egui::emath::easing::Easing;
    if thumb.stated_fades().is_some_and(<[_]>::is_empty) {
        return Some(HoverFade {
            duration: 0.0,
            delay: 0.0,
            easing: None,
        });
    }
    let transition = thumb.transition?;
    let easing = match transition.timing {
        Timing::Linear => Some(Easing::Linear),
        Timing::QuadInOut => Some(Easing::QuadraticInOut),
        _ => None,
    };
    if easing.is_none() {
        let path = crate::scroll::THUMB_TRANSITION_HOME;
        push_note(notes, Note::Unmapped { path });
    }
    let seconds = |ms: u32| (f64::from(ms) / 1000.0) as f32;
    Some(HoverFade {
        duration: seconds(transition.duration_ms),
        delay: seconds(transition.delay_ms),
        easing,
    })
}

/// A part's outline with the homes of its corners and stroke width ([`edge_at`]).
fn outline(part: &PartStyle, paths: [&'static str; 2], notes: &mut Vec<Note>) -> Outline {
    let (edge, align) = edge_at(part, paths, notes);
    Outline { edge, paths, align }
}

/// The selected tab's outline: [`outline`] of the tab as a tab bar draws it ([`drawn_tab`]).
fn tab_outline(part: &PartStyle, paths: [&'static str; 2], notes: &mut Vec<Note>) -> Outline {
    outline(&drawn_tab(part), paths, notes)
}

/// The selected tab's outline in `state`, `HOVER`, `PRESSED` or `DISABLED`, where the theme states a tab's
/// outline for it by the two queries ([`stated_for`]): the one outline egui's scope holds for a
/// state is the selected tab's, as at rest ([`tab_outline`]), so a tab bar's selected tab keeps
/// its line where a tab not selected is stated with none.
fn selected_tab_line(
    tb: &TabWidget,
    state: WidgetState,
    home: &'static str,
    notes: &mut Vec<Note>,
) -> Option<StateLine> {
    let own = tb.tab(TabQuery::new(state | WidgetState::SELECTED).asking(state));
    stated_for(&tb.tab(state), &own, PartStated::STROKE)
        .then(|| line_of(&drawn_tab(&own), home, notes))
}

/// A tab open to its page (`TabWidget`; kde-more.md K249) as a tab bar draws it and egui's scope
/// holds it: a stroke with no line along the bottom and one line on each of the other three sides
/// as that one line, corners square at the bottom and equal at the top as the upper radius; any
/// other tab as it is. The bar leaves the bottom open and the lower corners square (the
/// showcase's `demo::tab_bar`); egui's `Button` in the scope closes the outline and rounds all
/// four corners.
pub(crate) fn drawn_tab(part: &PartStyle) -> PartStyle {
    let mut drawn = part.clone();
    if let Stroke::Complex(sides) = part.stroke.prevailing() {
        let line = |side: &native_theme::StrokeSide| match side.paint {
            Paint::Solid(color) if side.width.is_finite() && side.width >= 0.0 => {
                Some((side.width, color))
            }
            _ => None,
        };
        let open = sides.bottom.width == 0.0 || matches!(sides.bottom.paint, Paint::None);
        if let Some((width, color)) = line(&sides.top)
            && open
            && line(&sides.right) == Some((width, color))
            && line(&sides.left) == Some((width, color))
        {
            drawn.stroke = Stroke::uniform_aligned(width, color, sides.align);
        }
    }
    if let CornerRadius::PerCorner {
        top_left,
        top_right,
        bottom_right,
        bottom_left,
    } = part.corners.radius
        && top_left == top_right
        && bottom_right == 0.0
        && bottom_left == 0.0
    {
        drawn.corners.radius = CornerRadius::Uniform(top_left);
    }
    drawn
}

/// The menu item's outline: its corners where stated, else, on the preset the table of homes
/// names `menu.panel(NONE).corners` the home of `menu.border.corner_radius` on (material-3,
/// whose menu rounds the panel alone), the panel's.
fn menu_outline(r: &ResolvedTheme, notes: &mut Vec<Note>) -> Outline {
    let m = &r.menu;
    let mut outline = outline(
        &m.item(WidgetState::NONE),
        ["menu.item(NONE).corners", "menu.item(NONE).stroke.width"],
        notes,
    );
    if outline.edge.radius.is_none() && r.preset == Preset::Material3 {
        let home = "menu.panel(NONE).corners";
        outline.edge.radius = radius_at(&m.panel(WidgetState::NONE), home, notes).map(|(v, _)| v);
        outline.paths[0] = home;
    }
    outline
}

/// The frame of a menu's popup: `menu.panel(NONE)`, each property and side `popover.panel`'s
/// where the menu states none (the 0.8.3 spec's E3).
fn menu_frame(r: &ResolvedTheme, notes: &mut Vec<Note>) -> SurfaceSource {
    surface(&r.menu.panel(WidgetState::NONE), MENU_PANEL_HOMES, notes).or(surface(
        &r.popover.panel,
        POPOVER_PANEL_HOMES,
        notes,
    ))
}

/// The eight homes of `menu.panel(NONE)` [`surface`] names.
const MENU_PANEL_HOMES: [&str; 8] = [
    "menu.panel(NONE).fill",
    "menu.panel(NONE).stroke.width",
    "menu.panel(NONE).corners",
    "menu.panel(NONE).padding.top",
    "menu.panel(NONE).padding.right",
    "menu.panel(NONE).padding.bottom",
    "menu.panel(NONE).padding.left",
    "menu.panel(NONE).shadows",
];

/// The eight homes of `popover.panel` [`surface`] names.
const POPOVER_PANEL_HOMES: [&str; 8] = [
    "popover.panel.fill",
    "popover.panel.stroke.width",
    "popover.panel.corners",
    "popover.panel.padding.top",
    "popover.panel.padding.right",
    "popover.panel.padding.bottom",
    "popover.panel.padding.left",
    "popover.panel.shadows",
];

/// The open list of a drop-down (the 0.8.3 spec's E3): `combo_box.list(NONE)` alone, and its
/// frame, each property and side `menu.panel`'s, then `popover.panel`'s, where the list states
/// none; the current row's look, `combo_box.item(HOVER)`, pressed `(HOVER|PRESSED)`, each
/// property where a rule states it for the state (kde-more.md K132); the chosen row's fill,
/// `combo_box.item(SELECTED)`'s alike, and its text, `combo_box.item_label(SELECTED)`'s; the padding
/// `combo_box.row_padding`, else the margin and padding `combo_box.item(NONE)` states, else
/// `list.row(NONE)`'s, each side; and `combo_box.max_rows`.
fn combo_box_list(r: &ResolvedTheme, notes: &mut Vec<Note>) -> ComboBoxListCell {
    use WidgetState as S;
    let cb = &r.combo_box;
    let list = cb.list(S::NONE);
    let own = surface(
        &list,
        [
            "combo_box.list(NONE).fill",
            "combo_box.list(NONE).stroke.width",
            "combo_box.list(NONE).corners",
            "combo_box.list(NONE).padding.top",
            "combo_box.list(NONE).padding.right",
            "combo_box.list(NONE).padding.bottom",
            "combo_box.list(NONE).padding.left",
            "combo_box.list(NONE).shadows",
        ],
        notes,
    );
    let frame = own.or(menu_frame(r, notes));
    let mut look = |item: &PartStyle, homes: [&'static str; 3]| {
        let [fill_home, width_home, corners_home] = homes;
        RowLook {
            fill: state_fill_at(item, fill_home, notes),
            line: state_line(item, width_home, notes),
            radius: if item.from_state.contains(PartStated::CORNERS) {
                radius_at(item, corners_home, notes)
            } else {
                None
            },
        }
    };
    let hovered = look(
        &cb.item(S::HOVER),
        [
            "combo_box.item(HOVER).fill",
            "combo_box.item(HOVER).stroke.width",
            "combo_box.item(HOVER).corners",
        ],
    );
    let pressed = look(
        &cb.item(S::HOVER | S::PRESSED),
        [
            "combo_box.item(HOVER|PRESSED).fill",
            "combo_box.item(HOVER|PRESSED).stroke.width",
            "combo_box.item(HOVER|PRESSED).corners",
        ],
    );
    let padding = match cb.row_padding {
        Some(e) => Sides {
            values: [Some(e.top), Some(e.right), Some(e.bottom), Some(e.left)],
            paths: [
                "combo_box.row_padding.top",
                "combo_box.row_padding.right",
                "combo_box.row_padding.bottom",
                "combo_box.row_padding.left",
            ],
        },
        None => outer_sides(
            &cb.item(S::NONE),
            [
                "combo_box.item(NONE).padding.top",
                "combo_box.item(NONE).padding.right",
                "combo_box.item(NONE).padding.bottom",
                "combo_box.item(NONE).padding.left",
            ],
        )
        .unwrap_or_else(|| {
            sides(
                &r.list.row(S::NONE),
                [
                    "list.row(NONE).padding.top",
                    "list.row(NONE).padding.right",
                    "list.row(NONE).padding.bottom",
                    "list.row(NONE).padding.left",
                ],
            )
        }),
    };
    ComboBoxListCell {
        own,
        frame,
        hovered,
        pressed,
        selection: state_fill_at(
            &cb.item(S::SELECTED),
            "combo_box.item(SELECTED).fill",
            notes,
        ),
        selection_text: text_color(&cb.item_label(S::SELECTED)),
        padding,
        max_rows: cb.max_rows,
    }
}

/// The sides, top, right, bottom and left, a panel's separator line may lie on: the side egui
/// paints it on, the panel's edge that faces the content (`egui/src/containers/panel.rs`,
/// `Panel::show_separator_line`). A status bar lies at the bottom, so its line faces the content
/// on its top; a toolbar at the top, on its bottom; a side bar on its right where it lies on the
/// left, on its left where it lies on the right, the side a theme resolved for that direction
/// states.
#[derive(Clone, Copy)]
enum Facing {
    Top,
    Bottom,
    Beside,
}

impl Facing {
    fn holds(self, side: usize) -> bool {
        match self {
            Self::Top => side == 0,
            Self::Bottom => side == 2,
            Self::Beside => side == 1 || side == 3,
        }
    }
}

/// The width and colour of the one side `part`'s per-side stroke draws a line on, where that is
/// a side `facing` holds; `None` where the stroke is not per side, draws on no side or on more
/// than one, or on another side, or in a paint with no single colour or an alignment the
/// connector does not know.
fn facing_line(part: &PartStyle, facing: Facing) -> Option<(f32, Rgba)> {
    let Stroke::Complex(sides) = &part.stroke else {
        return None;
    };
    if !part.stated.contains(PartStated::STROKE) || LineAlign::of(sides.align).is_none() {
        return None;
    }
    let mut drawn = [&sides.top, &sides.right, &sides.bottom, &sides.left]
        .into_iter()
        .enumerate()
        .filter(|(_, s)| s.width != 0.0 && !matches!(s.paint, Paint::None));
    let (side, line) = drawn.next()?;
    if drawn.next().is_some() || !facing.holds(side) {
        return None;
    }
    line.paint.fallback_color().map(|c| (line.width, rgba(c)))
}

/// The width of the line along `part`'s bottom side, where its stroke is stated: a stroke on
/// every side's width, the bottom side's of one stated per side, 0 where it draws no line there
/// (no stroke, or a bottom side in no paint); `None` where the stroke is not stated.
pub(crate) fn bottom_line_width(part: &PartStyle) -> Option<f32> {
    if !part.stated.contains(PartStated::STROKE) {
        return None;
    }
    Some(match &part.stroke {
        Stroke::None => 0.0,
        Stroke::Uniform { width, .. } => *width,
        Stroke::Complex(sides) if matches!(sides.bottom.paint, Paint::None) => 0.0,
        Stroke::Complex(sides) => sides.bottom.width,
    })
}

/// The colour of the line along `part`'s bottom side, where its stroke is stated and paints
/// there: a stroke on every side's colour, the bottom side's paint of one stated per side;
/// `None` where the stroke is not stated or the bottom side has no paint.
pub(crate) fn bottom_line_color(part: &PartStyle) -> Option<Rgba> {
    if !part.stated.contains(PartStated::STROKE) {
        return None;
    }
    match &part.stroke {
        Stroke::None => None,
        Stroke::Uniform { color, .. } => Some(rgba(*color)),
        Stroke::Complex(sides) => sides.bottom.paint.fallback_color().map(rgba),
    }
}

/// Whether `part` states a per-side stroke that draws a line on no side: no line at all.
fn no_side_drawn(part: &PartStyle) -> bool {
    let Stroke::Complex(sides) = &part.stroke else {
        return false;
    };
    part.stated.contains(PartStated::STROKE)
        && [&sides.top, &sides.right, &sides.bottom, &sides.left]
            .into_iter()
            .all(|s| s.width == 0.0 || matches!(s.paint, Paint::None))
}

/// [`facing_line`] of the panel `panel` (`"sidebar"`, `"toolbar"`, `"status_bar"`), at the side
/// egui paints its separator on: the contract's read of a panel's line.
#[cfg(test)]
pub(crate) fn panel_facing_line(part: &PartStyle, panel: &str) -> Option<(f32, Rgba)> {
    let facing = match panel {
        "sidebar" => Facing::Beside,
        "toolbar" => Facing::Bottom,
        "status_bar" => Facing::Top,
        _ => return None,
    };
    facing_line(part, facing)
}

/// [`bar_frame_draws`] of the bar `panel` (`"toolbar"`, `"status_bar"`): the contract's read of
/// whether the bar's frame draws its stroke in place of its separator line.
#[cfg(test)]
pub(crate) fn bar_frame_draws_stroke(part: &PartStyle, panel: &str) -> bool {
    match panel {
        "toolbar" => bar_frame_draws(part, Facing::Bottom),
        "status_bar" => bar_frame_draws(part, Facing::Top),
        _ => false,
    }
}

/// Whether a bar's frame (the toolbar's, the status bar's) draws `part`'s stated stroke itself,
/// as it is stated, in place of the panel's separator line, which draws one side alone: a stroke
/// on every side (or one `Stroke::prevailing` reduces to) as the frame's outline, or a stroke
/// stated per side that the install plugin draws side by side ([`crate::shadow::carrier::sided`]).
/// Not a line stated on the one side `facing` holds alone, which the separator draws as stated
/// ([`facing_line`]), nor a stroke that draws a line on no side ([`no_side_drawn`]): a
/// connector draws a bar's stated stroke and cuts nothing of it (kde.md B19, B21).
fn bar_frame_draws(part: &PartStyle, facing: Facing) -> bool {
    part.stated.contains(PartStated::STROKE)
        && facing_line(part, facing).is_none()
        && !no_side_drawn(part)
        && (matches!(part.stroke.prevailing(), Stroke::Uniform { .. })
            || crate::shadow::carrier::sided(part))
}

/// The line a bar's frame draws where it draws its stated stroke ([`bar_frame_draws`]), as
/// `style::frames::bar_like` lays it: its sided lines' widths above and below, or its outline's
/// width; `None` where the panel's separator draws the line.
fn bar_frame_line(part: &PartStyle, facing: Facing) -> Option<FrameLine> {
    if !bar_frame_draws(part, facing) {
        return None;
    }
    if crate::shadow::carrier::sided(part) {
        let [top, _, bottom, _] = crate::mapping::edge_strokes_of(part).map(|s| s.map(|s| s.width));
        return Some(FrameLine::Sides([top, bottom]));
    }
    stroke_width_of(part).map(FrameLine::Outline)
}

/// [`panel_edge`] of a bar: where its frame draws the stated stroke ([`bar_frame_draws`]), the
/// scope's `noninteractive.bg_stroke` is left as the base style has it, so that an application's
/// `Separator` or group frame in the bar keeps its line; the panel shows no separator line there
/// (`NativeThemeUiExt::native_separator_line`), so the bar's line is drawn once (datums-decision
/// §15).
fn bar_edge(
    part: &PartStyle,
    width_path: &'static str,
    facing: Facing,
    notes: &mut Vec<Note>,
) -> PanelEdge {
    if bar_frame_draws(part, facing) {
        return PanelEdge {
            color: None,
            width: None,
        };
    }
    panel_edge(part, width_path, facing, notes)
}

/// The toolbar scope's `noninteractive.bg_stroke`, the line an application's `Separator` in the
/// bar draws (kde-more.md K239, K951): `toolbar.separator(NONE)`'s where it takes the line
/// ([`separator_takes`]), its fill the colour and its least width `min_size[0]` the width, the
/// base style's width where that is unstated; else the bar's line ([`bar_edge`]).
fn toolbar_edge(bar: &PartStyle, separator: &PartStyle, notes: &mut Vec<Note>) -> PanelEdge {
    let edge = bar_edge(bar, "toolbar.bar(NONE).stroke.width", Facing::Bottom, notes);
    if !separator_takes(bar, separator) {
        return edge;
    }
    PanelEdge {
        color: fill(separator, "toolbar.separator(NONE).fill", notes),
        width: separator.min_size[0].map(|w| (w, "toolbar.separator(NONE).min_size[0]")),
    }
}

/// Whether the toolbar scope's line is `toolbar.separator(NONE)`'s: the theme states the
/// separator's fill and the panel draws no line of the bar's, the bar's frame drawing its
/// stated stroke ([`bar_frame_draws`]) or the bar stating a stroke that draws no line: none, one
/// 0 wide, or a line on no side ([`no_side_drawn`]; kde-breeze's, K951). Where the panel's
/// separator draws the bar's line, that line stays the scope's, the one field holding both.
pub(crate) fn separator_takes(bar: &PartStyle, separator: &PartStyle) -> bool {
    let no_line = bar.stated.contains(PartStated::STROKE)
        && match bar.stroke.prevailing() {
            Stroke::None => true,
            Stroke::Uniform { width, .. } => width == 0.0,
            Stroke::Complex(_) => no_side_drawn(bar),
        };
    reads::fill(separator).is_some() && (bar_frame_draws(bar, Facing::Bottom) || no_line)
}

/// Whether a panel framed as the toolbar shows no separator line: its frame draws the bar's
/// stated stroke ([`bar_frame_draws`]), or the scope's line is the toolbar separator's
/// ([`separator_takes`]), which is no line of the bar's.
pub(crate) fn toolbar_panel_unlined(bar: &PartStyle, separator: &PartStyle) -> bool {
    bar_frame_draws(bar, Facing::Bottom) || separator_takes(bar, separator)
}

/// A panel part's separator line, with the home of its width: a stroke on every side as one
/// line, or a line the theme states on the one side `facing` holds ([`facing_line`]), or none
/// where it states a line on no side (width 0); noted where stated per side otherwise and not
/// reduced ([`meet_stroke`]).
fn panel_edge(
    part: &PartStyle,
    width_path: &'static str,
    facing: Facing,
    notes: &mut Vec<Note>,
) -> PanelEdge {
    if let Some((width, color)) = facing_line(part, facing) {
        return PanelEdge {
            color: Some(color),
            width: Some((width, width_path)),
        };
    }
    if no_side_drawn(part) {
        return PanelEdge {
            color: None,
            width: Some((0.0, width_path)),
        };
    }
    meet_stroke(part, width_path, notes);
    PanelEdge {
        color: line(part),
        width: stroke_width_of(part).map(|w| (w, width_path)),
    }
}

/// A text style's colour and size, with the home of the size.
fn text(t: &TextStyle, home: &'static str) -> Text {
    Text {
        color: text_color(t),
        size: size(t, home),
    }
}

/// An icon's colour, where stated.
fn icon_color(icon: &IconStyle) -> Option<Rgba> {
    reads::icon(icon).map(rgba)
}

/// [`icon_color`] where a rule states it for the queried state ([`reads::state_icon`]).
fn state_icon_color(icon: &IconStyle) -> Option<Rgba> {
    reads::state_icon(icon).map(rgba)
}

/// An icon's stroke width where a rule states it for the queried state, read at `home`.
fn state_mark_width(icon: &IconStyle, home: &'static str) -> Read<f32> {
    icon.from_state
        .contains(IconStated::STROKE_WIDTH)
        .then_some(icon.stroke_width)
        .flatten()
        .map(|v| (v, home))
}

/// A text style's hovered and pressed colours where a rule states them for the state, the
/// text style `at` gives for a state.
fn hover_press_text(at: impl Fn(WidgetState) -> TextStyle) -> [Option<Rgba>; 2] {
    [
        state_text_color(&at(WidgetState::HOVER)),
        state_text_color(&at(WidgetState::PRESSED)),
    ]
}

/// An icon's size, where stated, with its home.
fn icon_size(icon: &IconStyle, home: &'static str) -> Read<f32> {
    icon.stated
        .contains(IconStated::SIZE)
        .then_some((icon.size, home))
}

/// A widget's disabled opacity, where stated, with its home.
fn opacity_at(v: Option<f32>, home: &'static str) -> Read<f32> {
    v.map(|v| (v, home))
}

/// Whether `r` states any look of a menu bar's title in any state: a fill, a line, corners or
/// the label's colour.
pub(crate) fn states_title_look(r: &ResolvedTheme) -> bool {
    use WidgetState as S;
    let look = PartStated::FILL | PartStated::STROKE | PartStated::CORNERS;
    [S::NONE, S::HOVER, S::PRESSED, S::OPEN, S::DISABLED]
        .into_iter()
        .any(|state| {
            r.menu_bar.item(state).stated.intersects(look)
                || text_color(&r.menu_bar.item_label(state)).is_some()
        })
}

/// [`CellSource`] of the 0.8.0 model. A checked, selected or open state's value is the one a
/// rule states for that state; a hover's or a press's as [`state_fill`] reads it.
pub(crate) fn cell_source(r: &ResolvedTheme, notes: &mut Vec<Note>) -> CellSource {
    use WidgetState as S;
    let b = &r.button;
    let rest = b.body(S::NONE);
    let primary = ButtonQuery::primary();
    let m = &r.menu;
    let item = m.item(S::NONE);
    let [bar_top, _, _, bar_left] = padding_of(&r.menu_bar.item(S::NONE));
    let i = &r.input;
    let field = i.field(S::NONE);
    let k = &r.checkbox;
    let indicator = k.indicator(S::NONE);
    let checkbox_container = k.container(S::NONE);
    let sb = &r.scrollbar;
    let sl = &r.slider;
    let p = &r.progress_bar;
    let track = p.track(S::NONE);
    let [_, _, _, track_left] = padding_of(&track);
    let tb = &r.tab;
    let tab = tb.tab(S::NONE);
    let side = &r.sidebar;
    let side_box = side.container(S::NONE);
    let tool = &r.toolbar;
    let bar = tool.bar(S::NONE);
    let l = &r.list;
    let list_box = l.container(S::NONE);
    let table = |state, alternate| {
        ListQuery::new(state).variant(ListKind {
            variant: ListVariant::Table,
            alternate,
        })
    };
    let sw = &r.switch;
    let sw_track = sw.track(S::NONE);
    let cb = &r.combo_box;
    let cb_field = cb.field(S::NONE);
    let sc = &r.segmented_control;
    let segment = sc.segment(S::NONE);
    let sc_track = sc.track(S::NONE);
    let x = &r.expander;
    let header = x.header(S::NONE);
    CellSource {
        button: ButtonCell {
            states: button_states(r, notes),
            pressed_label: state_text_color(&b.label(S::PRESSED)),
            primary_fill: fill(
                &b.body(primary),
                "button.body(NONE; variant=Primary).fill",
                notes,
            ),
            primary_text: text_color(&b.label(primary)),
            min_height: rest.min_size[1].map(|v| (v, "button.body(NONE).min_size[1]")),
            icon_gap: Some((b.icon_text_gap, "button.icon_text_gap")),
            padding: sides(
                &rest,
                [
                    "button.body(NONE).padding.top",
                    "button.body(NONE).padding.right",
                    "button.body(NONE).padding.bottom",
                    "button.body(NONE).padding.left",
                ],
            ),
            disabled_opacity: opacity_at(b.disabled_opacity, "button.disabled_opacity"),
            size: size(&b.label(S::NONE), "button.label(NONE).size_px"),
        },
        menu: MenuCell {
            hover_fill: state_fill_at(&m.item(S::HOVER), "menu.item(HOVER).fill", notes),
            text: [
                text_color(&m.item_label(S::NONE)),
                state_text_color(&m.item_label(S::HOVER)),
            ],
            shortcut: text_color(&m.shortcut(S::NONE)),
            outline: menu_outline(r, notes),
            hover_border: state_line(&m.item(S::HOVER), "menu.item(HOVER).stroke.width", notes),
            bar_padding: [
                bar_left.map(|v| (v, "menu_bar.item(NONE).padding.left")),
                bar_top.map(|v| (v, "menu_bar.item(NONE).padding.top")),
            ],
            bar_fill: [
                state_fill(
                    &r.menu_bar.item(S::HOVER),
                    "menu_bar.item(HOVER).fill",
                    notes,
                ),
                state_fill(&r.menu_bar.item(S::OPEN), "menu_bar.item(OPEN).fill", notes),
            ],
            bar_text: [
                state_text_color(&r.menu_bar.item_label(S::HOVER)),
                state_text_color(&r.menu_bar.item_label(S::OPEN)),
            ],
            bar_rest_text: text_color(&r.menu_bar.item_label(S::NONE)),
            bar_line: [
                state_line(
                    &r.menu_bar.item(S::HOVER),
                    "menu_bar.item(HOVER).stroke.width",
                    notes,
                ),
                state_line(
                    &r.menu_bar.item(S::OPEN),
                    "menu_bar.item(OPEN).stroke.width",
                    notes,
                ),
            ],
            bar_radius: radius_of(&r.menu_bar.item(S::NONE)),
            bar_own: states_title_look(r),
            separator: fill(&m.separator(S::NONE), "menu.separator(NONE).fill", notes),
            padding: sides(
                &item,
                [
                    "menu.item(NONE).padding.top",
                    "menu.item(NONE).padding.right",
                    "menu.item(NONE).padding.bottom",
                    "menu.item(NONE).padding.left",
                ],
            ),
            // a height the item is held to is a row height; a least height alone, a floor
            row_height: item.max_size[1].map(|v| (v, "menu.item(NONE).max_size[1]")),
            min_row_height: item.min_size[1].map(|v| (v, "menu.item(NONE).min_size[1]")),
            frame: menu_frame(r, notes),
            icon_gap: Some((m.icon_text_gap, "menu.icon_text_gap")),
            size: size(&m.item_label(S::NONE), "menu.item_label(NONE).size_px"),
        },
        input: InputCell {
            text: {
                let [hover, press] = hover_press_text(|s| i.text(s));
                [text_color(&i.text(S::NONE)), hover, press]
            },
            outline: outline(
                &field,
                [
                    "input.field(NONE).corners",
                    "input.field(NONE).stroke.width",
                ],
                notes,
            ),
            state_border: [
                state_line(&i.field(S::HOVER), "input.field(HOVER).stroke.width", notes),
                state_line(
                    &i.field(S::PRESSED),
                    "input.field(PRESSED).stroke.width",
                    notes,
                ),
            ],
            placeholder: text_color(&i.placeholder(S::NONE)),
            selection: Some(rgba(r.colors.text_selection.background)),
            selection_text: Some(rgba(r.colors.text_selection.foreground)),
            padding: sides(
                &field,
                [
                    "input.field(NONE).padding.top",
                    "input.field(NONE).padding.right",
                    "input.field(NONE).padding.bottom",
                    "input.field(NONE).padding.left",
                ],
            ),
            size: size(&i.text(S::NONE), "input.text(NONE).size_px"),
            line: {
                let text = i.text(S::NONE);
                text.stated
                    .contains(TextStated::LINE_HEIGHT)
                    .then_some((text.line_height, "input.text(NONE).line_height"))
            },
            disabled_opacity: opacity_at(i.disabled_opacity, "input.disabled_opacity"),
        },
        checkbox: CheckboxCell {
            fill: [
                fill_at(&indicator, "checkbox.indicator(NONE).fill", notes),
                state_fill_at(
                    &k.indicator(S::HOVER),
                    "checkbox.indicator(HOVER).fill",
                    notes,
                ),
                state_fill_at(
                    &k.indicator(S::PRESSED),
                    "checkbox.indicator(PRESSED).fill",
                    notes,
                ),
            ],
            mark: [
                icon_color(&k.checkmark(S::CHECKED)),
                state_icon_color(&k.checkmark(S::HOVER)),
                state_icon_color(&k.checkmark(S::PRESSED)),
            ],
            outline: outline(
                &indicator,
                [
                    "checkbox.indicator(NONE).corners",
                    "checkbox.indicator(NONE).stroke.width",
                ],
                notes,
            ),
            state_border: [
                state_line(
                    &k.indicator(S::HOVER),
                    "checkbox.indicator(HOVER).stroke.width",
                    notes,
                ),
                pressed_line(
                    |q| k.indicator(q),
                    S::PRESSED | S::HOVER,
                    "checkbox.indicator(PRESSED).stroke.width",
                    notes,
                ),
            ],
            mark_width: [
                k.checkmark(S::NONE)
                    .stroke_width
                    .map(|v| (v, "checkbox.checkmark(NONE).stroke_width")),
                state_mark_width(
                    &k.checkmark(S::HOVER),
                    "checkbox.checkmark(HOVER).stroke_width",
                ),
                state_mark_width(
                    &k.checkmark(S::PRESSED),
                    "checkbox.checkmark(PRESSED).stroke_width",
                ),
            ],
            label: text(&k.label(S::NONE), "checkbox.label(NONE).size_px"),
            indicator: indicator.min_size[0].map(|v| (v, "checkbox.indicator(NONE).min_size[0]")),
            row: checkbox_container.min_size[1]
                .map(|v| (v, "checkbox.container(NONE).min_size[1]")),
            row_padding: row_padding(
                &checkbox_container,
                [
                    "checkbox.container(NONE).padding.top",
                    "checkbox.container(NONE).padding.bottom",
                ],
            ),
            label_gap: Some((k.label_gap, "checkbox.label_gap")),
            disabled_opacity: opacity_at(k.disabled_opacity, "checkbox.disabled_opacity"),
            mark_room: MarkRoom::Padding(sides(
                &indicator,
                [
                    "checkbox.indicator(NONE).padding.top",
                    "checkbox.indicator(NONE).padding.right",
                    "checkbox.indicator(NONE).padding.bottom",
                    "checkbox.indicator(NONE).padding.left",
                ],
            )),
        },
        radio: radio_cell(r, notes),
        tooltip: text(&r.tooltip.text, "tooltip.text.size_px"),
        popover: text(&r.popover.text, "popover.text.size_px"),
        dialog: DialogCell {
            body: text(&r.dialog.body, "dialog.body.size_px"),
            title_size: size(&r.dialog.title, "dialog.title.size_px"),
            button_gap: Some((r.dialog.button_gap, "dialog.button_gap")),
        },
        scrollbar: ScrollbarCell {
            track: fill(&sb.track(S::NONE), "scrollbar.track(NONE).fill", notes),
            thumb: thumb(r, notes),
            min_thumb: Some((sb.min_thumb_length, "scrollbar.min_thumb_length")),
            radius: thumb_radius(&sb.thumb(S::NONE), notes),
            transition: thumb_transition(&sb.thumb(S::NONE), notes),
        },
        slider: SliderCell {
            fill: fill(
                &sl.active_track(S::NONE),
                "slider.active_track(NONE).fill",
                notes,
            ),
            track: fill_at(&sl.track(S::NONE), "slider.track(NONE).fill", notes),
            disabled_opacity: opacity_at(sl.disabled_opacity, "slider.disabled_opacity"),
            thumb_diameter: sl.thumb(S::NONE).min_size[0]
                .map(|v| (v, "slider.thumb(NONE).min_size[0]")),
            thumb: [
                fill_at(&sl.thumb(S::NONE), "slider.thumb(NONE).fill", notes),
                state_fill_at(&sl.thumb(S::HOVER), "slider.thumb(HOVER).fill", notes),
                state_fill_at(&sl.thumb(S::PRESSED), "slider.thumb(PRESSED).fill", notes),
            ],
            radius: radius_at(&sl.track(S::NONE), "slider.track(NONE).corners", notes),
        },
        progress_bar: ProgressBarCell {
            fill: fill(&p.fill(S::NONE), "progress_bar.fill(NONE).fill", notes),
            track: fill(&track, "progress_bar.track(NONE).fill", notes),
            height: track.min_size[1].map(|v| (v, "progress_bar.track(NONE).min_size[1]")),
            gap: track_left.map(|v| (v, "progress_bar.track(NONE).padding.left")),
        },
        tab: TabCell {
            fill: [
                fill_at(&tab, "tab.tab(NONE).fill", notes),
                state_fill_at(&tb.tab(S::HOVER), "tab.tab(HOVER).fill", notes),
                state_fill_at(&tb.tab(S::PRESSED), "tab.tab(PRESSED).fill", notes),
            ],
            text: [
                text_color(&tb.label(S::NONE)),
                state_text_color(&tb.label(S::HOVER)),
                state_text_color(&tb.label(S::PRESSED)),
            ],
            // the selected tab's outline is the tab's (the table of homes' `tab.border` rows)
            outline: tab_outline(
                &tb.tab(S::SELECTED),
                [
                    "tab.tab(SELECTED).corners",
                    "tab.tab(SELECTED).stroke.width",
                ],
                notes,
            ),
            selected_line: crate::convert::part_line_widths(&tb.tab(S::SELECTED)),
            state_border: [
                selected_tab_line(tb, S::HOVER, "tab.tab(HOVER|SELECTED).stroke.width", notes),
                selected_tab_line(
                    tb,
                    S::PRESSED,
                    "tab.tab(PRESSED|SELECTED).stroke.width",
                    notes,
                ),
            ],
            // the selected tab's fill as the theme states it for that query, the tab's own where
            // no rule states one for `SELECTED`: egui paints a selected tab in `selection.bg_fill`
            // alone, which would else stay the base's selection colour (adwaita: a selected tab
            // with no fill, gnome-black-box.md GN-46)
            selected_fill: fill(&tb.tab(S::SELECTED), "tab.tab(SELECTED).fill", notes),
            selected_text: state_text_color(&tb.label(S::SELECTED)),
            bar_fill: fill(&tb.bar(S::NONE), "tab.bar(NONE).fill", notes),
            min_height: tab.min_size[1].map(|v| (v, "tab.tab(NONE).min_size[1]")),
            item_gap: tb.item_gap.map(|v| (v, "tab.item_gap")),
            padding: sides(
                &tab,
                [
                    "tab.tab(NONE).padding.top",
                    "tab.tab(NONE).padding.right",
                    "tab.tab(NONE).padding.bottom",
                    "tab.tab(NONE).padding.left",
                ],
            ),
            size: size(&tb.label(S::NONE), "tab.label(NONE).size_px"),
            line: {
                let label = tb.label(S::NONE);
                label
                    .stated
                    .contains(TextStated::LINE_HEIGHT)
                    .then_some((label.line_height, "tab.label(NONE).line_height"))
            },
        },
        sidebar: SidebarCell {
            panel: PanelCell {
                fill: fill(&side_box, "sidebar.container(NONE).fill", notes),
                text: text(
                    &side.item_label(S::NONE),
                    "sidebar.item_label(NONE).size_px",
                ),
                edge: panel_edge(
                    &side_box,
                    "sidebar.container(NONE).stroke.width",
                    Facing::Beside,
                    notes,
                ),
            },
            selection: state_fill(
                &side.item(S::SELECTED),
                "sidebar.item(SELECTED).fill",
                notes,
            ),
            selection_text: state_text_color(&side.item_label(S::SELECTED)),
            item_fill: [
                state_fill_at(&side.item(S::HOVER), "sidebar.item(HOVER).fill", notes),
                state_fill_at(&side.item(S::PRESSED), "sidebar.item(PRESSED).fill", notes),
            ],
            item_text: hover_press_text(|s| side.item_label(s)),
        },
        toolbar: ToolbarCell {
            panel: PanelCell {
                fill: fill(&bar, "toolbar.bar(NONE).fill", notes),
                text: text(
                    &tool.button_label(S::NONE),
                    "toolbar.button_label(NONE).size_px",
                ),
                edge: toolbar_edge(&bar, &tool.separator(S::NONE), notes),
            },
            bar_height: bar.min_size[1].map(|v| (v, "toolbar.bar(NONE).min_size[1]")),
            frame_line: bar_frame_line(&bar, Facing::Bottom),
            panel_line: !toolbar_panel_unlined(&bar, &tool.separator(S::NONE)),
            item_gap: tool.item_gap.map(|v| (v, "toolbar.item_gap")),
            rest: Capsule {
                fill: fill_at(&tool.button(S::NONE), "toolbar.button(NONE).fill", notes),
                radius: radius_at(&tool.button(S::NONE), "toolbar.button(NONE).corners", notes),
            },
            button_fill: [
                state_fill(&tool.button(S::HOVER), "toolbar.button(HOVER).fill", notes),
                state_fill(
                    &tool.button(S::PRESSED),
                    "toolbar.button(PRESSED).fill",
                    notes,
                ),
            ],
            button_border: [
                state_line(
                    &tool.button(S::HOVER),
                    "toolbar.button(HOVER).stroke.width",
                    notes,
                ),
                state_line(
                    &tool.button(S::PRESSED),
                    "toolbar.button(PRESSED).stroke.width",
                    notes,
                ),
            ],
            button_text: hover_press_text(|s| tool.button_label(s)),
            padding: sides(
                &bar,
                [
                    "toolbar.bar(NONE).padding.top",
                    "toolbar.bar(NONE).padding.right",
                    "toolbar.bar(NONE).padding.bottom",
                    "toolbar.bar(NONE).padding.left",
                ],
            ),
            button_padding: sides(
                &tool.button(S::NONE),
                [
                    "toolbar.button(NONE).padding.top",
                    "toolbar.button(NONE).padding.right",
                    "toolbar.button(NONE).padding.bottom",
                    "toolbar.button(NONE).padding.left",
                ],
            ),
            button_outline: outline(
                &tool.button(S::NONE),
                [
                    "toolbar.button(NONE).corners",
                    "toolbar.button(NONE).stroke.width",
                ],
                notes,
            ),
        },
        status_bar: PanelCell {
            fill: fill(&r.status_bar.bar, "status_bar.bar.fill", notes),
            text: text(&r.status_bar.label, "status_bar.label.size_px"),
            edge: bar_edge(
                &r.status_bar.bar,
                "status_bar.bar.stroke.width",
                Facing::Top,
                notes,
            ),
        },
        status_bar_gap: r.status_bar.item_gap.map(|v| (v, "status_bar.item_gap")),
        list: ListCell {
            selection: state_fill(
                &l.highlight(S::SELECTED),
                "list.highlight(SELECTED).fill",
                notes,
            ),
            selection_text: state_text_color(&l.item_label(S::SELECTED)),
            grid: Some(rgba(l.grid_color)),
            width: {
                let home = "list.container(NONE).stroke.width";
                meet_stroke(&list_box, home, notes);
                stroke_width_of(&list_box).map(|v| (v, home))
            },
            radius: radius_at(&list_box, "list.container(NONE).corners", notes),
            row_height: l.row(S::NONE).min_size[1].map(|v| (v, "list.row(NONE).min_size[1]")),
            highlight: [
                state_fill_at(&l.highlight(S::HOVER), "list.highlight(HOVER).fill", notes),
                state_fill_at(
                    &l.highlight(S::PRESSED),
                    "list.highlight(PRESSED).fill",
                    notes,
                ),
            ],
            item: text(&l.item_label(S::NONE), "list.item_label(NONE).size_px"),
            header_text: text_color(&l.header_label(S::NONE)),
            table_header: fill(
                &l.header(table(S::NONE, false)),
                "list.header(NONE).fill",
                notes,
            ),
            table_header_line: bottom_line_color(&l.header(table(S::NONE, false))),
            table_row: [
                state_fill(
                    &l.highlight(table(S::HOVER, false)),
                    "list.highlight(HOVER).fill",
                    notes,
                ),
                state_fill(
                    &l.highlight(table(S::SELECTED, false)),
                    "list.highlight(SELECTED).fill",
                    notes,
                ),
            ],
            table_stripe: fill(
                &l.row(table(S::NONE, true)),
                "list.row(NONE; alternate=true).fill",
                notes,
            ),
            table_padding: sides(
                &l.row(table(S::NONE, false)),
                [
                    "list.row(NONE).padding.top",
                    "list.row(NONE).padding.right",
                    "list.row(NONE).padding.bottom",
                    "list.row(NONE).padding.left",
                ],
            ),
            grid_shown: l.grid_shown,
            grid_width: l.grid_width.map(|v| (v, "list.grid_width")),
            header_line_width: bottom_line_width(&l.header(table(S::NONE, false)))
                .map(|v| (v, "list.header(NONE).stroke.width")),
            alternate_rows: l.alternate_rows,
        },
        separator: SeparatorCell {
            color: Some(rgba(r.separator.color)),
            width: Some((r.separator.thickness, "separator.thickness")),
        },
        switch: SwitchCell {
            checked: state_fill(&sw.track(S::CHECKED), "switch.track(CHECKED).fill", notes),
            fill: [
                fill_at(&sw_track, "switch.track(NONE).fill", notes),
                state_fill_at(&sw.track(S::HOVER), "switch.track(HOVER).fill", notes),
                state_fill_at(&sw.track(S::PRESSED), "switch.track(PRESSED).fill", notes),
            ],
            radius: radius_at(&sw_track, "switch.track(NONE).corners", notes),
            height: sw_track.min_size[1].map(|v| (v, "switch.track(NONE).min_size[1]")),
            disabled_opacity: opacity_at(sw.disabled_opacity, "switch.disabled_opacity"),
        },
        spinner: SpinnerCell {
            color: Some(rgba(r.spinner.color)),
            diameter: Some((r.spinner.diameter, "spinner.diameter")),
            min_diameter: Some((r.spinner.min_diameter, "spinner.min_diameter")),
        },
        combo_box: ComboBoxCell {
            fill: [
                fill_at(&cb_field, "combo_box.field(NONE).fill", notes),
                state_fill_at(&cb.field(S::HOVER), "combo_box.field(HOVER).fill", notes),
                state_fill_at(
                    &cb.field(S::PRESSED),
                    "combo_box.field(PRESSED).fill",
                    notes,
                ),
            ],
            text: text(&cb.label(S::NONE), "combo_box.label(NONE).size_px"),
            text_states: hover_press_text(|s| cb.label(s)),
            outline: outline(
                &cb_field,
                [
                    "combo_box.field(NONE).corners",
                    "combo_box.field(NONE).stroke.width",
                ],
                notes,
            ),
            state_border: [
                state_line(
                    &cb.field(S::HOVER),
                    "combo_box.field(HOVER).stroke.width",
                    notes,
                ),
                state_line(
                    &cb.field(S::PRESSED),
                    "combo_box.field(PRESSED).stroke.width",
                    notes,
                ),
            ],
            open_fill: state_fill(&cb.field(S::OPEN), "combo_box.field(OPEN).fill", notes),
            open_border: state_line_color(
                &cb.field(S::OPEN),
                "combo_box.field(OPEN).stroke.color",
                notes,
            ),
            min_height: cb_field.min_size[1].map(|v| (v, "combo_box.field(NONE).min_size[1]")),
            arrow: icon_size(&cb.chevron(S::NONE), "combo_box.chevron(NONE).size"),
            arrow_area: cb
                .arrow_area_width
                .map(|v| (v, "combo_box.arrow_area_width")),
            padding: sides(
                &cb_field,
                [
                    "combo_box.field(NONE).padding.top",
                    "combo_box.field(NONE).padding.right",
                    "combo_box.field(NONE).padding.bottom",
                    "combo_box.field(NONE).padding.left",
                ],
            ),
            disabled_opacity: opacity_at(cb.disabled_opacity, "combo_box.disabled_opacity"),
        },
        combo_box_list: combo_box_list(r, notes),
        segmented_control: SegmentedControlCell {
            fill: [
                fill_at(&sc_track, "segmented_control.track(NONE).fill", notes),
                state_fill_at(
                    &sc.segment(S::HOVER),
                    "segmented_control.segment(HOVER).fill",
                    notes,
                ),
                state_fill_at(
                    &sc.segment(S::PRESSED),
                    "segmented_control.segment(PRESSED).fill",
                    notes,
                ),
            ],
            text: text(&sc.label(S::NONE), "segmented_control.label(NONE).size_px"),
            text_states: hover_press_text(|s| sc.label(s)),
            outline: outline(
                &sc_track,
                [
                    "segmented_control.track(NONE).corners",
                    "segmented_control.track(NONE).stroke.width",
                ],
                notes,
            ),
            state_border: [
                state_line(
                    &sc.segment(S::HOVER),
                    "segmented_control.segment(HOVER).stroke.width",
                    notes,
                ),
                state_line(
                    &sc.segment(S::PRESSED),
                    "segmented_control.segment(PRESSED).stroke.width",
                    notes,
                ),
            ],
            selected_fill: state_fill(
                &sc.segment(S::SELECTED),
                "segmented_control.segment(SELECTED).fill",
                notes,
            ),
            selected_text: state_text_color(&sc.label(S::SELECTED)),
            height: segment.min_size[1].map(|v| (v, "segmented_control.segment(NONE).min_size[1]")),
            separator: Some((sc.separator_width, "segmented_control.separator_width")),
            padding: sides(
                &segment,
                [
                    "segmented_control.segment(NONE).padding.top",
                    "segmented_control.segment(NONE).padding.right",
                    "segmented_control.segment(NONE).padding.bottom",
                    "segmented_control.segment(NONE).padding.left",
                ],
            ),
            disabled_opacity: opacity_at(sc.disabled_opacity, "segmented_control.disabled_opacity"),
        },
        expander: ExpanderCell {
            fill: [
                state_fill_at(&x.header(S::HOVER), "expander.header(HOVER).fill", notes),
                state_fill_at(
                    &x.header(S::PRESSED),
                    "expander.header(PRESSED).fill",
                    notes,
                ),
            ],
            text: text(
                &x.header_label(S::NONE),
                "expander.header_label(NONE).size_px",
            ),
            text_states: hover_press_text(|s| x.header_label(s)),
            outline: outline(
                &x.container(S::NONE),
                [
                    "expander.container(NONE).corners",
                    "expander.container(NONE).stroke.width",
                ],
                notes,
            ),
            header_height: header.min_size[1].map(|v| (v, "expander.header(NONE).min_size[1]")),
            padding: sides(
                &header,
                [
                    "expander.header(NONE).padding.top",
                    "expander.header(NONE).padding.right",
                    "expander.header(NONE).padding.bottom",
                    "expander.header(NONE).padding.left",
                ],
            ),
            framed: x.frame_enabled == Some(true),
            arrow: icon_size(&x.arrow(S::NONE), "expander.arrow(NONE).size"),
        },
        link: text(&r.link.label(S::NONE), "link.label(NONE).size_px"),
        splitter: SplitterCell {
            color: fill(
                &r.splitter.handle(S::NONE),
                "splitter.handle(NONE).fill",
                notes,
            ),
            hover: state_fill(
                &r.splitter.handle(S::HOVER),
                "splitter.handle(HOVER).fill",
                notes,
            ),
            pressed: state_fill(
                &r.splitter.handle(S::PRESSED),
                "splitter.handle(PRESSED).fill",
                notes,
            ),
            width: Some((r.splitter.divider_width, "splitter.divider_width")),
            grab: r.splitter.grab_width.map(|v| (v, "splitter.grab_width")),
        },
        scaled_up: r.context.text_scale > 1.0,
    }
}

/// The unchecked radio button's circle and label, and the sizes both its cells share. Its
/// corners are read by none, as egui draws a circle, and its dot's colour by the checked cells
/// alone ([`checked_radio`]).
fn radio_cell(r: &ResolvedTheme, notes: &mut Vec<Note>) -> CheckboxCell {
    use WidgetState as S;
    let k = &r.radio;
    let indicator = k.indicator(S::NONE);
    let container = k.container(S::NONE);
    let width = "radio.indicator(NONE).stroke.width";
    meet_stroke(&indicator, width, notes);
    let (line, align) = edge(&indicator);
    let hover = k.indicator(S::HOVER);
    let press = k.indicator(S::PRESSED);
    CheckboxCell {
        fill: [
            fill_at(&indicator, "radio.indicator(NONE).fill", notes),
            state_fill_at(&hover, "radio.indicator(HOVER).fill", notes),
            state_fill_at(&press, "radio.indicator(PRESSED).fill", notes),
        ],
        mark: [None; 3],
        outline: Outline {
            edge: Edge {
                radius: None,
                ..line
            },
            paths: ["radio.indicator(NONE).corners", width],
            align,
        },
        state_border: [
            state_line(&hover, "radio.indicator(HOVER).stroke.width", notes),
            pressed_line(
                |q| k.indicator(q),
                S::PRESSED | S::HOVER,
                "radio.indicator(PRESSED).stroke.width",
                notes,
            ),
        ],
        mark_width: [None; 3],
        label: text(&k.label(S::NONE), "radio.label(NONE).size_px"),
        indicator: indicator.min_size[0].map(|v| (v, "radio.indicator(NONE).min_size[0]")),
        row: container.min_size[1].map(|v| (v, "radio.container(NONE).min_size[1]")),
        row_padding: row_padding(
            &container,
            [
                "radio.container(NONE).padding.top",
                "radio.container(NONE).padding.bottom",
            ],
        ),
        label_gap: Some((k.label_gap, "radio.label_gap")),
        disabled_opacity: opacity_at(k.disabled_opacity, "radio.disabled_opacity"),
        mark_room: MarkRoom::Dot(
            k.dot(S::NONE).min_size[0].map(|v| (v, "radio.dot(NONE).min_size[0]")),
        ),
    }
}

/// A role's disabled look: the label's and the fill's values a rule states for the disabled
/// state, and the role's resting outline that fill is drawn under.
fn disabled(
    label: &TextStyle,
    part: &PartStyle,
    home: &'static str,
    rest: &PartStyle,
    notes: &mut Vec<Note>,
) -> Disabled {
    let (outline, align) = edge(rest);
    Disabled {
        text: state_text_color(label),
        fill: state_fill_at(part, home, notes),
        outline: outline.color,
        align,
        border: None,
    }
}

/// A disabled tab bar's tabs and strip: the tab not selected as [`disabled`] reads it, with the
/// selected tab's outline, which the scope holds for both ([`selected_tab_line`]); the selected
/// tab's fill and label, each where the theme states it for `DISABLED` by the two queries
/// ([`stated_for`]).
fn disabled_tabs(tb: &TabWidget, notes: &mut Vec<Note>) -> DisabledTabs {
    use WidgetState as S;
    let off_on = TabQuery::new(S::DISABLED | S::SELECTED).asking(S::DISABLED);
    let (tab, tab_on) = (tb.tab(S::DISABLED), tb.tab(off_on));
    let (label, label_on) = (tb.label(S::DISABLED), tb.label(off_on));
    DisabledTabs {
        tab: Disabled {
            border: selected_tab_line(
                tb,
                S::DISABLED,
                "tab.tab(DISABLED|SELECTED).stroke.width",
                notes,
            )
            .map(|line| (line, edge(&drawn_tab(&tab_on)).1)),
            ..disabled(
                &label,
                &tab,
                "tab.tab(DISABLED).fill",
                &drawn_tab(&tb.tab(S::SELECTED)),
                notes,
            )
        },
        selected_fill: stated_for(&tab, &tab_on, PartStated::FILL)
            .then(|| fill(&tab_on, "tab.tab(DISABLED|SELECTED).fill", notes))
            .flatten(),
        selected_text: text_stated_for(&label, &label_on, TextStated::COLOR)
            .then(|| text_color(&label_on))
            .flatten(),
        bar: state_fill(&tb.bar(S::DISABLED), "tab.bar(DISABLED).fill", notes),
    }
}

/// The border a rule states for the queried state ([`state_line`]), and where it lies.
fn state_edge(
    part: &PartStyle,
    home: &'static str,
    notes: &mut Vec<Note>,
) -> Option<(StateLine, LineAlign)> {
    state_line(part, home, notes).map(|line| (line, edge(part).1))
}

/// The homes a note names a [`MarkedBox`]'s values by: its fill and outline width at rest, the
/// hovered and the pressed ones.
struct MarkedHomes {
    fill: &'static str,
    width: &'static str,
    state_fill: [&'static str; 2],
    state_width: [&'static str; 2],
}

/// The check mark's width in the box `flag` marks, at rest, hovered and pressed, each where a
/// rule states it, by the two queries ([`icon_stated_for`]), with its home of `homes`.
fn checkmark_widths(
    k: &CheckboxWidget,
    flag: WidgetState,
    homes: [&'static str; 3],
) -> [Read<f32>; 3] {
    use WidgetState as S;
    // the mark's width where a rule states it for `asked`, the query `at`'s asking it
    let width = |asked: WidgetState, at: WidgetState, home: &'static str| {
        let own = k.checkmark(StyleQuery::new(at).asking(asked));
        icon_stated_for(&k.checkmark(asked), &own, IconStated::STROKE_WIDTH)
            .then_some(own.stroke_width)
            .flatten()
            .map(|v| (v, home))
    };
    let [rest, hover, press] = homes;
    [
        width(flag, flag, rest),
        width(S::HOVER, S::HOVER | flag, hover),
        width(S::PRESSED, S::PRESSED | flag, press),
    ]
}

/// The box `flag` marks (`CHECKED`, `INDETERMINATE`): its fill and its outline's width where a
/// rule states them for the flag; its outline colour, the flag's query's, transparent for one
/// stated as none (0.8.0 spec §10, rule 2), so the box does not keep the unchecked box's over its
/// own fill; its `mark_width` as given; and under the pointer and
/// pressed, each of fill and outline the combined state's where the theme states it
/// for `HOVER` or `PRESSED`, else `None`, and the box keeps egui's own treatment of the hover or
/// the press (0.8.0 spec §2, `from_state`: a connector that keeps its own treatment of one flag
/// asks the two queries, the flag alone and the combined state asking it; [`stated_for`]). The
/// pressed outline is the box's pressed with the pointer over it ([`pressed_line`]).
/// `indicator` is the box at a query: the check box's, or the radio's circle.
fn marked_box(
    indicator: &dyn Fn(StyleQuery) -> PartStyle,
    flag: WidgetState,
    mark_width: [Read<f32>; 3],
    homes: MarkedHomes,
    notes: &mut Vec<Note>,
) -> MarkedBox {
    use WidgetState as S;
    let part = indicator(flag.into());
    // the box at `state | flag`, asking `state`
    let own = |state: WidgetState| indicator(StyleQuery::new(state | flag).asking(state));
    let stated_fill = |state: WidgetState, home: &'static str, notes: &mut Vec<Note>| {
        let own = own(state);
        stated_for(&indicator(state.into()), &own, PartStated::FILL)
            .then(|| fill_at(&own, home, notes))
            .flatten()
    };
    let stated_line = |state: WidgetState, home: &'static str, notes: &mut Vec<Note>| {
        let own = own(state);
        stated_for(&indicator(state.into()), &own, PartStated::STROKE)
            .then(|| line_of(&own, home, notes))
    };
    let [hover_fill, press_fill] = homes.state_fill;
    let [hover_width, press_width] = homes.state_width;
    MarkedBox {
        fill: state_fill_at(&part, homes.fill, notes),
        width: state_line(&part, homes.width, notes).and_then(|line| line.width),
        outline: line_of(&part, homes.width, notes).color,
        align: edge(&part).1,
        state_fill: [
            stated_fill(S::HOVER, hover_fill, notes),
            stated_fill(S::PRESSED, press_fill, notes),
        ],
        state_border: [
            stated_line(S::HOVER, hover_width, notes),
            pressed_line(indicator, S::PRESSED | S::HOVER | flag, press_width, notes),
        ],
        mark_width,
    }
}

/// The check box `k`'s checked box, or its mixed one where `flag` is `INDETERMINATE`
/// ([`marked_box`]).
fn checkbox_box(k: &CheckboxWidget, flag: WidgetState, notes: &mut Vec<Note>) -> MarkedBox {
    let (mark, homes) = if flag == WidgetState::INDETERMINATE {
        (
            [
                "checkbox.checkmark(INDETERMINATE).stroke_width",
                "checkbox.checkmark(HOVER|INDETERMINATE).stroke_width",
                "checkbox.checkmark(PRESSED|INDETERMINATE).stroke_width",
            ],
            MarkedHomes {
                fill: "checkbox.indicator(INDETERMINATE).fill",
                width: "checkbox.indicator(INDETERMINATE).stroke.width",
                state_fill: [
                    "checkbox.indicator(HOVER|INDETERMINATE).fill",
                    "checkbox.indicator(PRESSED|INDETERMINATE).fill",
                ],
                state_width: [
                    "checkbox.indicator(HOVER|INDETERMINATE).stroke.width",
                    "checkbox.indicator(PRESSED|INDETERMINATE).stroke.width",
                ],
            },
        )
    } else {
        (
            [
                "checkbox.checkmark(CHECKED).stroke_width",
                "checkbox.checkmark(HOVER|CHECKED).stroke_width",
                "checkbox.checkmark(PRESSED|CHECKED).stroke_width",
            ],
            MarkedHomes {
                fill: "checkbox.indicator(CHECKED).fill",
                width: "checkbox.indicator(CHECKED).stroke.width",
                state_fill: [
                    "checkbox.indicator(HOVER|CHECKED).fill",
                    "checkbox.indicator(PRESSED|CHECKED).fill",
                ],
                state_width: [
                    "checkbox.indicator(HOVER|CHECKED).stroke.width",
                    "checkbox.indicator(PRESSED|CHECKED).stroke.width",
                ],
            },
        )
    };
    let widths = checkmark_widths(k, flag, mark);
    marked_box(&|q| k.indicator(q), flag, widths, homes, notes)
}

/// The mixed check box of the 0.8.0 theme `r`, as a rule states it for `INDETERMINATE`, the
/// checked one where none does ([`super::mixed_checkbox_state`]): the
/// box ([`checkbox_box`]) and its mark's colour at rest and, where the theme states one for
/// `HOVER` or `PRESSED` by the two queries ([`stated_for`]), the combined state's.
pub(crate) fn mixed_box(r: &ResolvedTheme, notes: &mut Vec<Note>) -> MixedBox {
    use WidgetState as S;
    let k = &r.checkbox;
    let flag = super::mixed_checkbox_state(r);
    let state_mark = |state: WidgetState| {
        let own = k.checkmark(StyleQuery::new(state | flag).asking(state));
        icon_stated_for(&k.checkmark(state), &own, IconStated::COLOR)
            .then(|| icon_color(&own))
            .flatten()
    };
    MixedBox {
        look: checkbox_box(k, flag, notes),
        mark: [
            state_icon_color(&k.checkmark(flag)),
            state_mark(S::HOVER),
            state_mark(S::PRESSED),
        ],
    }
}

/// The radio's checked circle, read as the checked check box is, its dot's fill the mark's
/// colour: at rest `radio.dot(CHECKED)`'s, hovered, pressed and disabled the combined state's
/// where the theme states one for that state by the two queries ([`stated_for`]); hovered and
/// pressed with none the one at rest, as egui's own text colour on the theme's fill may not be
/// seen.
fn checked_radio(r: &ResolvedTheme, notes: &mut Vec<Note>) -> CheckedBox {
    use WidgetState as S;
    let k = &r.radio;
    let rest = fill(&k.dot(S::CHECKED), "radio.dot(CHECKED).fill", notes);
    let off_on = StyleQuery::new(S::DISABLED | S::CHECKED).asking(S::DISABLED);
    let (circle_off, circle_off_on) = (k.indicator(S::DISABLED), k.indicator(off_on));
    let (label_off, label_off_on) = (k.label(S::DISABLED), k.label(off_on));
    let state_dot = |state: WidgetState, home: &'static str, notes: &mut Vec<Note>| {
        let own = k.dot(StyleQuery::new(state | S::CHECKED).asking(state));
        stated_for(&k.dot(state), &own, PartStated::FILL)
            .then(|| fill(&own, home, notes))
            .flatten()
    };
    CheckedBox {
        look: marked_box(
            &|q| k.indicator(q),
            S::CHECKED,
            [None; 3],
            MarkedHomes {
                fill: "radio.indicator(CHECKED).fill",
                width: "radio.indicator(CHECKED).stroke.width",
                state_fill: [
                    "radio.indicator(HOVER|CHECKED).fill",
                    "radio.indicator(PRESSED|CHECKED).fill",
                ],
                state_width: [
                    "radio.indicator(HOVER|CHECKED).stroke.width",
                    "radio.indicator(PRESSED|CHECKED).stroke.width",
                ],
            },
            notes,
        ),
        mark: [
            rest,
            state_dot(S::HOVER, "radio.dot(HOVER|CHECKED).fill", notes).or(rest),
            state_dot(S::PRESSED, "radio.dot(PRESSED|CHECKED).fill", notes).or(rest),
        ],
        disabled_fill: stated_for(&circle_off, &circle_off_on, PartStated::FILL)
            .then(|| {
                fill_at(
                    &circle_off_on,
                    "radio.indicator(DISABLED|CHECKED).fill",
                    notes,
                )
            })
            .flatten(),
        disabled_mark: state_dot(S::DISABLED, "radio.dot(DISABLED|CHECKED).fill", notes),
        disabled_border: stated_for(&circle_off, &circle_off_on, PartStated::STROKE).then(|| {
            (
                line_of(
                    &circle_off_on,
                    "radio.indicator(DISABLED|CHECKED).stroke.width",
                    notes,
                ),
                edge(&circle_off_on).1,
            )
        }),
        disabled_label: if text_stated_for(&label_off, &label_off_on, TextStated::COLOR) {
            text_color(&label_off_on)
        } else {
            state_text_color(&label_off)
        },
    }
}

/// [`VariantSource`] of the 0.8.0 model. A disabled or checked value is the one a rule states
/// for that state. The checked box's fill and outline under the pointer or pressed keep egui's
/// own treatment of the hover or the press, each property apart, unless the theme states one
/// for it (0.8.0 spec §2, `from_state`: the state alone, or the combined state asking it;
/// [`stated_for`]), and are then the combined state's value; a checked box's disabled fill,
/// mark, outline and label likewise (the label else the unchecked disabled box's), and the
/// checked switch's disabled track. The disabled box takes
/// the outline a rule states for the disabled state, else keeps its resting one.
pub(crate) fn variant_source(r: &ResolvedTheme, notes: &mut Vec<Note>) -> VariantSource {
    use WidgetState as S;
    let b = &r.button;
    let cb = &r.combo_box;
    let k = &r.checkbox;
    let i = &r.input;
    let primary_disabled = ButtonQuery::primary().with_state(S::DISABLED);
    let off_on = StyleQuery::new(S::DISABLED | S::CHECKED).asking(S::DISABLED);
    let (box_off, box_off_on) = (k.indicator(S::DISABLED), k.indicator(off_on));
    let mark_off_on = k.checkmark(off_on);
    let (label_off, label_off_on) = (k.label(S::DISABLED), k.label(off_on));
    let track_off_on = r.switch.track(off_on);
    VariantSource {
        button: Disabled {
            border: state_edge(
                &b.body(S::DISABLED),
                "button.body(DISABLED).stroke.width",
                notes,
            ),
            ..disabled(
                &b.label(S::DISABLED),
                &b.body(S::DISABLED),
                "button.body(DISABLED).fill",
                &b.body(S::NONE),
                notes,
            )
        },
        primary: PrimaryDisabled {
            fill: state_fill(
                &b.body(primary_disabled),
                "button.body(DISABLED; variant=Primary).fill",
                notes,
            ),
            text: state_text_color(&b.label(primary_disabled)),
        },
        combo_box: Disabled {
            border: state_edge(
                &cb.field(S::DISABLED),
                "combo_box.field(DISABLED).stroke.width",
                notes,
            ),
            ..disabled(
                &cb.label(S::DISABLED),
                &cb.field(S::DISABLED),
                "combo_box.field(DISABLED).fill",
                &cb.field(S::NONE),
                notes,
            )
        },
        checkbox: Disabled {
            border: state_edge(
                &k.indicator(S::DISABLED),
                "checkbox.indicator(DISABLED).stroke.width",
                notes,
            ),
            ..disabled(
                &k.label(S::DISABLED),
                &k.indicator(S::DISABLED),
                "checkbox.indicator(DISABLED).fill",
                &k.indicator(S::NONE),
                notes,
            )
        },
        checked: CheckedBox {
            look: checkbox_box(k, S::CHECKED, notes),
            mark: [None; 3],
            disabled_fill: stated_for(&box_off, &box_off_on, PartStated::FILL)
                .then(|| {
                    fill_at(
                        &box_off_on,
                        "checkbox.indicator(DISABLED|CHECKED).fill",
                        notes,
                    )
                })
                .flatten(),
            disabled_mark: icon_stated_for(
                &k.checkmark(S::DISABLED),
                &mark_off_on,
                IconStated::COLOR,
            )
            .then(|| icon_color(&mark_off_on))
            .flatten(),
            disabled_border: stated_for(&box_off, &box_off_on, PartStated::STROKE).then(|| {
                (
                    line_of(
                        &box_off_on,
                        "checkbox.indicator(DISABLED|CHECKED).stroke.width",
                        notes,
                    ),
                    edge(&box_off_on).1,
                )
            }),
            disabled_label: if text_stated_for(&label_off, &label_off_on, TextStated::COLOR) {
                text_color(&label_off_on)
            } else {
                state_text_color(&label_off)
            },
        },
        radio: Disabled {
            border: state_edge(
                &r.radio.indicator(S::DISABLED),
                "radio.indicator(DISABLED).stroke.width",
                notes,
            ),
            ..disabled(
                &r.radio.label(S::DISABLED),
                &r.radio.indicator(S::DISABLED),
                "radio.indicator(DISABLED).fill",
                &r.radio.indicator(S::NONE),
                notes,
            )
        },
        radio_checked: checked_radio(r, notes),
        input: Disabled {
            text: state_text_color(&i.text(S::DISABLED)),
            fill: state_fill_at(&i.field(S::DISABLED), "input.field(DISABLED).fill", notes),
            outline: None,
            align: LineAlign::Outside,
            border: state_edge(
                &i.field(S::DISABLED),
                "input.field(DISABLED).stroke.width",
                notes,
            ),
        },
        slider_track: state_fill_at(
            &r.slider.track(S::DISABLED),
            "slider.track(DISABLED).fill",
            notes,
        ),
        slider_fill: state_fill(
            &r.slider.active_track(S::DISABLED),
            "slider.active_track(DISABLED).fill",
            notes,
        ),
        switch: [
            state_fill(
                &r.switch.track(S::DISABLED),
                "switch.track(DISABLED).fill",
                notes,
            ),
            stated_for(
                &r.switch.track(S::DISABLED),
                &track_off_on,
                PartStated::FILL,
            )
            .then(|| fill(&track_off_on, "switch.track(DISABLED|CHECKED).fill", notes))
            .flatten(),
        ],
        menu: state_text_color(&r.menu.item_label(S::DISABLED)),
        list: state_text_color(&r.list.item_label(S::DISABLED)),
        link: state_text_color(&r.link.label(S::DISABLED)),
        toolbar: {
            let part = r.toolbar.button(S::DISABLED);
            Capsule {
                fill: state_fill_at(&part, "toolbar.button(DISABLED).fill", notes),
                radius: if part.from_state.contains(PartStated::CORNERS) {
                    radius_at(&part, "toolbar.button(DISABLED).corners", notes)
                } else {
                    None
                },
            }
        },
        toolbar_label: state_text_color(&r.toolbar.button_label(S::DISABLED)),
        tab: disabled_tabs(&r.tab, notes),
    }
}

/// A surface's frame reads from its part, each with its home: `<home>.fill`,
/// `<home>.stroke.width`, `<home>.corners`, `<home>.padding.<side>` and `<home>.shadows`. A
/// stroke stated per side is the frame's sided lines: the install plugin draws them on the five
/// surfaces' frames (`shadow::carrier::Surface::lines_drawn`) and on a bar's where it draws its
/// stroke ([`bar_surface`]), and on a popup's (`style::roles`, `popup_frame`).
fn surface(part: &PartStyle, homes: [&'static str; 8], notes: &mut Vec<Note>) -> SurfaceSource {
    surface_noting(part, homes, (true, true), notes)
}

/// [`surface`] of a panel, whose stroke is its separator line ([`panel_edge`]): a line on the
/// one side `facing` holds is drawn there, and a line on no side is none, so neither is a note of
/// the panel's frame (`style::frames::panel_like` strokes none); a line on other sides is noted,
/// as no plugin draws a panel's sided lines.
fn panel_surface(
    part: &PartStyle,
    homes: [&'static str; 8],
    facing: Facing,
    notes: &mut Vec<Note>,
) -> SurfaceSource {
    let noted = facing_line(part, facing).is_none() && !no_side_drawn(part);
    surface_noting(part, homes, (noted, false), notes)
}

/// [`surface`] of a bar, the toolbar or the status bar: where its frame draws the stated stroke
/// ([`bar_frame_draws`]), the frame's outline or its sided lines, which the install plugin
/// draws (`style::frames::bar_like`); else [`panel_surface`]'s, with no line of the frame's own,
/// the separator ([`bar_edge`]) drawing the line on the side `facing` holds.
fn bar_surface(
    part: &PartStyle,
    homes: [&'static str; 8],
    facing: Facing,
    notes: &mut Vec<Note>,
) -> SurfaceSource {
    if bar_frame_draws(part, facing) {
        return surface_noting(part, homes, (false, true), notes);
    }
    SurfaceSource {
        stroke: None,
        width: None,
        ..panel_surface(part, homes, facing, notes)
    }
}

/// [`surface`], its stroke noted where egui cannot draw it only where `stroke_noted`, its sides
/// drawn by the plugin only where `sides_drawn`.
fn surface_noting(
    part: &PartStyle,
    homes: [&'static str; 8],
    (stroke_noted, sides_drawn): (bool, bool),
    notes: &mut Vec<Note>,
) -> SurfaceSource {
    let [fill_home, width, corners, top, right, bottom, left, shadows] = homes;
    meet_corners(part, corners, notes);
    // a stroke the install plugin draws side by side is no note (the 0.8.3 spec, E10)
    let lines = (sides_drawn && crate::shadow::carrier::sided(part)).then(|| {
        let widths = crate::mapping::edge_strokes_of(part).map(|s| s.map(|s| s.width));
        (widths, width)
    });
    if stroke_noted && lines.is_none() {
        meet_stroke(part, width, notes);
    }
    let (edge, align) = edge(part);
    SurfaceSource {
        lines,
        fill: fill(part, fill_home, notes),
        stroke: edge.color,
        width: edge.width.map(|v| (v, width)),
        align,
        radius: edge.radius.map(|v| (v, corners)),
        padding: sides(part, [top, right, bottom, left]),
        shadow: shadowed(part),
        drop: drop_shadow(part, shadows),
    }
}

/// The fill of the top panel's frame (`Surface::Panel(Top)`) where its bar paints none, a fill
/// stated `Paint::None` (kde-breeze's tool bar, K971): egui would show eframe's clear colour
/// through a transparent panel, so the panel takes the colour of what lies under it
/// (datums-decision §16.4), `window.tools_area(normal)`'s fill where the theme states
/// `window.tools_area_placement` `QtMainWindow` (K950), else `window.frame(normal)`'s; `None`
/// where the bar states a fill of its own or none at all, or where what lies under it states no
/// fill, the frame then as the bar's reads give it.
pub(crate) fn ground_under_top_bar(
    r: &ResolvedTheme,
    bar: &PartStyle,
    notes: &mut Vec<Note>,
) -> Option<Rgba> {
    if !(bar.stated.contains(PartStated::FILL) && matches!(bar.fill, Paint::None)) {
        return None;
    }
    let normal = WindowState::default();
    match r.window.tools_area_placement {
        Some(ToolsAreaPlacement::QtMainWindow) => fill(
            &r.window.tools_area(normal),
            "window.tools_area(normal).fill",
            notes,
        ),
        _ => fill(&r.window.frame(normal), "window.frame(normal).fill", notes),
    }
}

/// The fill of a tool bar's frame at the window's foot (`Surface::ToolbarAtFoot`) where its bar
/// paints none, a fill stated `Paint::None`: the window's, `window.frame(normal)`'s fill (K971: a
/// `QMainWindow`'s bottom tool bar shows the Window colour, active and inactive; the tools area of
/// K950 lies at the top only); `None` where the bar states a fill of its own or none at all, or
/// the window states no fill, the frame then as the bar's reads give it.
pub(crate) fn ground_under_foot_bar(
    r: &ResolvedTheme,
    bar: &PartStyle,
    notes: &mut Vec<Note>,
) -> Option<Rgba> {
    if !(bar.stated.contains(PartStated::FILL) && matches!(bar.fill, Paint::None)) {
        return None;
    }
    fill(
        &r.window.frame(WindowState::default()),
        "window.frame(normal).fill",
        notes,
    )
}

/// The eight homes [`surface`] names, of the part whose path is `$p`.
macro_rules! homes {
    ($p:literal) => {
        [
            concat!($p, ".fill"),
            concat!($p, ".stroke.width"),
            concat!($p, ".corners"),
            concat!($p, ".padding.top"),
            concat!($p, ".padding.right"),
            concat!($p, ".padding.bottom"),
            concat!($p, ".padding.left"),
            concat!($p, ".shadows"),
        ]
    };
}

/// [`FrameSource`] of the 0.8.0 model; `inactive` is the same theme resolved for a window that
/// is not active (`ThemeContext::window_active` false), whose title bar the
/// `WindowTitleBar` frame fills from (the table of homes' `window.inactive_title_bar_background`
/// row).
pub(crate) fn frame_source(
    r: &ResolvedTheme,
    inactive: &ResolvedTheme,
    notes: &mut Vec<Note>,
) -> FrameSource {
    use WidgetState as S;
    let window = WindowState::default();
    FrameSource {
        window: surface(
            &r.window.frame(window),
            homes!("window.frame(normal)"),
            notes,
        ),
        window_lined: r.window.frame(window).stated.contains(PartStated::STROKE),
        title_bar: fill(
            &inactive.window.title_bar(window),
            "window.title_bar(normal).fill",
            notes,
        ),
        title_bar_line: {
            const WIDTH: &str = "window.title_bar(normal).stroke.width";
            let part = r.window.title_bar(window);
            meet_stroke(&part, WIDTH, notes);
            let (edge, align) = edge(&part);
            (edge.color, edge.width.map(|w| (w, WIDTH)), align)
        },
        dialog: {
            let mut dialog = surface(&r.dialog.panel, homes!("dialog.panel"), notes);
            // egui's modal has one area: the padding of content with neither header nor footer
            dialog.padding.values = r.dialog.content_padding(false, false);
            dialog
        },
        popover: surface(&r.popover.panel, homes!("popover.panel"), notes),
        tooltip: surface(&r.tooltip.panel, homes!("tooltip.panel"), notes),
        card: surface(
            &r.card.container(S::NONE),
            homes!("card.container(NONE)"),
            notes,
        ),
        group_box: surface(
            &r.group_box.container(S::NONE),
            homes!("group_box.container(NONE)"),
            notes,
        ),
        sidebar: panel_surface(
            &r.sidebar.container(S::NONE),
            homes!("sidebar.container(NONE)"),
            Facing::Beside,
            notes,
        ),
        toolbar: {
            let bar = r.toolbar.bar(S::NONE);
            let mut toolbar = bar_surface(&bar, homes!("toolbar.bar(NONE)"), Facing::Bottom, notes);
            if let Some(ground) = ground_under_top_bar(r, &bar, notes) {
                toolbar.fill = Some(ground);
            }
            toolbar
        },
        toolbar_at_foot: {
            let bar = r.toolbar.bar(S::NONE);
            let mut toolbar = bar_surface(&bar, homes!("toolbar.bar(NONE)"), Facing::Bottom, notes);
            if let Some(ground) = ground_under_foot_bar(r, &bar, notes) {
                toolbar.fill = Some(ground);
            }
            toolbar
        },
        status_bar: bar_surface(
            &r.status_bar.bar,
            homes!("status_bar.bar"),
            Facing::Top,
            notes,
        ),
        bar_lines: [
            toolbar_panel_unlined(&r.toolbar.bar(S::NONE), &r.toolbar.separator(S::NONE)),
            bar_frame_draws(&r.status_bar.bar, Facing::Top),
        ],
        shadow_color: rgba(r.colors.shadow),
        window_margin: r.layout.window_margin,
    }
}

/// Every source of one scheme's styles from the 0.8.0 model, an unstated hover or press taking
/// egui's own treatment (0.8.0 spec §10, rule 0); `inactive` as [`frame_source`] takes it.
///
/// # Errors
///
/// [`focus_ring_source`]'s.
/// Each state's `$p(<state>).shadows` home of a part asked at the states `$state`, with the
/// state; with a `$field` named, that one's in place of `shadows`.
macro_rules! layer_homes {
    ($p:literal, [$($state:ident),+]) => {
        layer_homes!($p, "shadows", [$($state),+])
    };
    ($p:literal, $field:literal, [$($state:ident),+]) => {
        [$((WidgetState::$state, concat!($p, "(", stringify!($state), ").", $field))),+]
    };
}

/// An inner layer of a part whose label egui draws in the same call as its fill cannot lie
/// between the two (the 0.8.3 spec, E10, Q8): the push button's body, the drop-down's field and
/// the expander's header (the widgets crate's `Button`, `ComboBox` and `Expander`). Where one
/// of those parts states one at a state the widget is drawn in, a [`Note::Unmapped`] at that
/// state's `shadows`; its outer layers are drawn.
fn note_inner_layers(r: &ResolvedTheme, notes: &mut Vec<Note>) {
    let inner = |part: &native_theme::PartStyle| {
        part.stated.contains(PartStated::SHADOWS)
            && part
                .shadows
                .as_deref()
                .is_some_and(|layers| layers.iter().any(|layer| layer.inset))
    };
    let button = layer_homes!(
        "button.body",
        [NONE, HOVER, PRESSED, FOCUS_VISIBLE, CHECKED, DISABLED]
    );
    let field = layer_homes!(
        "combo_box.field",
        [NONE, HOVER, PRESSED, FOCUS_VISIBLE, OPEN, DISABLED]
    );
    let header = layer_homes!("expander.header", [NONE, HOVER, PRESSED, FOCUSED, DISABLED]);
    for (state, path) in button {
        if inner(&r.button.body(state)) {
            push_note(notes, Note::Unmapped { path });
        }
    }
    for (state, path) in field {
        if inner(&r.combo_box.field(state)) {
            push_note(notes, Note::Unmapped { path });
        }
    }
    for (state, path) in header {
        if inner(&r.expander.header(state)) {
            push_note(notes, Note::Unmapped { path });
        }
    }
}

/// A [`Note::Unread`] at `typography.rendering.hinting` where the theme lays a mnemonic's line as
/// KDE's Qt does (`typography.mnemonic_line` `QtBand`) and its hinting was not read: the line is
/// then laid by the light functions ([`crate::fonts::mnemonic_line`]); the homes
/// [`crate::widgets::mnemonic_line_unmapped`] names.
fn note_unread_hinting(r: &ResolvedTheme, notes: &mut Vec<Note>) {
    for unread in crate::widgets::mnemonic_line_unmapped(r) {
        push_note(notes, Note::Unread { path: unread.0 });
    }
}

/// A [`Note::Unread`] at each colour of a menu bar's titles the theme leaves unstated, the
/// homes [`crate::widgets::menu_bar_title_unmapped`] names: the titles are then drawn in the
/// menu rows' resting text, no colour standing in for the title's own.
fn note_unread_titles(r: &ResolvedTheme, notes: &mut Vec<Note>) {
    for unread in crate::widgets::menu_bar_title_unmapped(r) {
        push_note(notes, Note::Unread { path: unread.0 });
    }
}

/// A [`Note::Unmapped`] at the fades of each field that states one whose timing draws no curve,
/// or one of a property other than its line, the one [`crate::input_frame`] and
/// [`crate::text_area_frame`] fade: they change it at once. Where a field says nothing of fades,
/// the same at the transition of each state, one the state takes over from the rest noted there.
fn note_field_fades(r: &ResolvedTheme, notes: &mut Vec<Note>) {
    let rest = WidgetState::NONE;
    let input = layer_homes!(
        "input.field",
        "transition",
        [NONE, HOVER, PRESSED, FOCUSED, DISABLED]
    );
    let text_area = layer_homes!(
        "text_area.field",
        "transition",
        [NONE, HOVER, PRESSED, FOCUSED, DISABLED]
    );
    let of_input: &dyn Fn(WidgetState) -> PartStyle = &|state| r.input.field(state);
    let of_text_area: &dyn Fn(WidgetState) -> PartStyle = &|state| r.text_area.field(state);
    for (homes, of) in [(input, of_input), (text_area, of_text_area)] {
        let base = of(rest);
        if base.stated_fades().is_some() {
            continue;
        }
        for (state, path) in homes {
            let transition = of(state).transition;
            let own = state == rest || transition != base.transition;
            if own && crate::Motion::of(r, transition, path).is_err() {
                push_note(notes, Note::Unmapped { path });
            }
        }
    }
    for (part, path) in [
        (r.input.field(rest), "input.field(NONE).fades"),
        (r.text_area.field(rest), "text_area.field(NONE).fades"),
    ] {
        let undrawn = part.stated_fades().unwrap_or_default().iter().any(|fade| {
            !PartStated::STROKE.contains(fade.properties)
                || crate::Motion::of(r, Some(fade.transition), path).is_err()
        });
        if undrawn {
            push_note(notes, Note::Unmapped { path });
        }
    }
}

pub(crate) fn sources(
    r: &ResolvedTheme,
    inactive: &ResolvedTheme,
    notes: &mut Vec<Note>,
) -> Mapped<Box<Sources>> {
    note_inner_layers(r, notes);
    crate::popups::note_transitions(r, notes);
    crate::scroll::note_transitions(r, notes);
    note_field_fades(r, notes);
    note_unread_hinting(r, notes);
    note_unread_titles(r, notes);
    Ok(Box::new(Sources {
        base: base_source(r, notes),
        cells: cell_source(r, notes),
        variants: variant_source(r, notes),
        frames: frame_source(r, inactive, notes),
        focus_ring: focus_ring_source(r)?,
        part_rings: part_ring_sources(r, notes),
        edit_ring: edit_ring_source(r, r.combo_box.edit_focus.as_ref(), &EDIT_RING, notes),
        edit_arrow_ring: edit_ring_source(
            r,
            r.combo_box.edit_arrow_focus.as_ref(),
            &EDIT_ARROW_RING,
            notes,
        ),
        area_rings: area_ring_sources(r, notes),
        carriers: crate::shadow::carrier::CarrierSource::of(r),
        frame_paths: crate::style::frame_paths::FramePathSource::of(r),
    }))
}

/// The homes of a focus indicator's fields, which a note names where egui cannot draw them:
/// the global ring's (`focus_ring`), or a part's own (`PartStyle.focus`) at the state the part
/// is asked at.
pub(crate) struct RingHomes {
    kind: &'static str,
    stroke_width: &'static str,
    offset: &'static str,
    offset_sides: &'static str,
    inner_stroke: &'static str,
    inner_width: &'static str,
    corners: &'static str,
    travel: &'static str,
    transition: &'static str,
    exit_transition: &'static str,
}

/// The [`RingHomes`] of the indicator at `$p` followed by `$at`.
macro_rules! ring_homes {
    ($p:literal, $at:literal) => {
        RingHomes {
            kind: concat!($p, $at, ".kind"),
            stroke_width: concat!($p, $at, ".stroke.width"),
            offset: concat!($p, $at, ".offset"),
            offset_sides: concat!($p, $at, ".offset_sides"),
            inner_stroke: concat!($p, $at, ".inner_stroke"),
            inner_width: concat!($p, $at, ".inner_stroke.width"),
            corners: concat!($p, $at, ".corners"),
            travel: concat!($p, $at, ".travel"),
            transition: concat!($p, $at, ".transition"),
            exit_transition: concat!($p, $at, ".exit_transition"),
        }
    };
}

/// The global ring's homes.
const GLOBAL_RING: RingHomes = ring_homes!("focus_ring", "");

/// The homes of an editable combo box's ring and of its arrow's own.
const EDIT_RING: RingHomes = ring_homes!("combo_box.edit_focus", "");
const EDIT_ARROW_RING: RingHomes = ring_homes!("combo_box.edit_arrow_focus", "");

/// The [`RingHomes`] of the part `$p`'s own ring asked at `FOCUSED` and at `FOCUS_VISIBLE`.
macro_rules! part_ring_homes {
    ($p:literal) => {
        [
            ring_homes!($p, "(FOCUSED).focus"),
            ring_homes!($p, "(FOCUS_VISIBLE).focus"),
        ]
    };
}

/// The part whose fill and stroke a role's cell reads, asked at `state`, with the homes of its
/// own ring's fields at `FOCUSED` and at `FOCUS_VISIBLE` (README, the focus ring's table); `None`
/// for a role that draws no focusable part, whose widgets take the global ring.
fn focus_part(
    r: &ResolvedTheme,
    role: crate::Role,
    state: WidgetState,
) -> Option<(PartStyle, [RingHomes; 2])> {
    use crate::Role as R;
    Some(match role {
        R::Button => (r.button.body(state), part_ring_homes!("button.body")),
        R::Input => (r.input.field(state), part_ring_homes!("input.field")),
        R::Checkbox => (
            r.checkbox.indicator(state),
            part_ring_homes!("checkbox.indicator"),
        ),
        R::Radio => (
            r.radio.indicator(state),
            part_ring_homes!("radio.indicator"),
        ),
        R::Slider => (r.slider.thumb(state), part_ring_homes!("slider.thumb")),
        R::Tab => (r.tab.tab(state), part_ring_homes!("tab.tab")),
        R::Switch => (r.switch.track(state), part_ring_homes!("switch.track")),
        R::ComboBox => (
            r.combo_box.field(state),
            part_ring_homes!("combo_box.field"),
        ),
        R::SegmentedControl => (
            r.segmented_control.segment(state),
            part_ring_homes!("segmented_control.segment"),
        ),
        R::Expander => (
            r.expander.header(state),
            part_ring_homes!("expander.header"),
        ),
        R::Menu => (r.menu.item(state), part_ring_homes!("menu.item")),
        R::List => (r.list.row(state), part_ring_homes!("list.row")),
        R::Toolbar => (r.toolbar.button(state), part_ring_homes!("toolbar.button")),
        R::Sidebar => (r.sidebar.item(state), part_ring_homes!("sidebar.item")),
        _ => return None,
    })
}

/// The part that holds a whole control, asked at `state`, with the homes of its focus's fields and
/// of its corners at `FOCUSED` and at `FOCUS_VISIBLE`, where it states a focus: a check box's or a
/// radio button's indicator and its label, a slider's rail and its handles, a switch's track and
/// its label, a list's rows, a side bar's items. `None` where it states nothing of one, and for any other role. Its ring
/// (`FocusKind::Ring`) goes round the whole control.
fn focus_container(
    r: &ResolvedTheme,
    role: crate::Role,
    state: WidgetState,
) -> Option<(PartStyle, [RingHomes; 2], [&'static str; 2])> {
    let (part, homes, corners) = match role {
        crate::Role::Checkbox => (
            r.checkbox.container(state),
            part_ring_homes!("checkbox.container"),
            [
                "checkbox.container(FOCUSED).corners",
                "checkbox.container(FOCUS_VISIBLE).corners",
            ],
        ),
        crate::Role::Radio => (
            r.radio.container(state),
            part_ring_homes!("radio.container"),
            [
                "radio.container(FOCUSED).corners",
                "radio.container(FOCUS_VISIBLE).corners",
            ],
        ),
        crate::Role::Slider => (
            r.slider.container(state),
            part_ring_homes!("slider.container"),
            [
                "slider.container(FOCUSED).corners",
                "slider.container(FOCUS_VISIBLE).corners",
            ],
        ),
        crate::Role::Switch => (
            r.switch.container(state),
            part_ring_homes!("switch.container"),
            [
                "switch.container(FOCUSED).corners",
                "switch.container(FOCUS_VISIBLE).corners",
            ],
        ),
        crate::Role::List => (
            r.list.container(state),
            part_ring_homes!("list.container"),
            [
                "list.container(FOCUSED).corners",
                "list.container(FOCUS_VISIBLE).corners",
            ],
        ),
        crate::Role::Sidebar => (
            r.sidebar.container(state),
            part_ring_homes!("sidebar.container"),
            [
                "sidebar.container(FOCUSED).corners",
                "sidebar.container(FOCUS_VISIBLE).corners",
            ],
        ),
        _ => return None,
    };
    part.stated
        .contains(PartStated::FOCUS)
        .then_some((part, homes, corners))
}

/// `src`, the ring `part` states, as one round the whole control: with the part's corners, whose
/// home is `path`.
///
/// # Errors
///
/// [`Unmapped`] `path` where the ring has no corners of its own and the part's are concentric,
/// which needs the radius of what holds the control.
fn round_whole(
    src: FocusRingSource,
    part: &PartStyle,
    path: &'static str,
) -> Mapped<FocusRingSource> {
    use crate::plugin::RingCorners;

    let corners = match stated_corners(part.corners.radius) {
        Some(corners) => corners,
        None if src.corners.is_some() => RingCorners::Radii([0.0; 4]),
        None => return Err(Unmapped(path)),
    };
    Ok(FocusRingSource {
        around: Some((corners, path)),
        ..src
    })
}

/// The ring `part` states as its own, its fields' homes `homes`: `None` where it states none, and,
/// with a [`Note::Unmapped`] at the field's home, where it states one egui cannot draw. A part
/// that is `lined` may state a line under its label instead, which the widgets crate draws: no
/// ring and no note. With `whole`, the home of the part's corners, the ring is one round the whole
/// control ([`round_whole`]).
fn own_ring_source(
    r: &ResolvedTheme,
    part: &PartStyle,
    homes: &RingHomes,
    (lined, whole): (bool, Option<&'static str>),
    notes: &mut Vec<Note>,
) -> Option<FocusRingSource> {
    let ring = part.focus.as_deref()?;
    if lined && super::focus_underline_of(part).is_some() {
        return None;
    }
    let source = if matches!(ring.stroke, Stroke::Complex(_)) {
        Err(Unmapped(homes.stroke_width))
    } else {
        indicator_source(r, ring, homes).and_then(|src| match whole {
            Some(path) => round_whole(src, part, path),
            None => Ok(src),
        })
    };
    match source {
        Ok(src) => Some(src),
        Err(Unmapped(path)) => {
            push_note(notes, Note::Unmapped { path });
            None
        }
    }
}

/// What each role's part ([`focus_part`]) states of its own ring in each variant, asked at
/// `FOCUSED` for a focus that followed no key press and at `FOCUS_VISIBLE` for one that did (0.8.0
/// spec §2, `FocusIndicator`), a checked check box's or radio button's (`Selected`,
/// `SelectedDisabled`) with `CHECKED` ([`own_ring_source`]). The part that holds a whole control
/// has a ring of its own beside its part's ([`focus_container`]). Where a check box's, a radio
/// button's or a slider's container states any focus, none included, and the indicator or the
/// handle nothing of one, that one has no ring, the scheme's neither; a list's and a side bar's
/// says nothing of a widget the application puts in it (`crate::plugin::holds_others`).
fn part_ring_sources(r: &ResolvedTheme, notes: &mut Vec<Note>) -> crate::style::PartRingSources {
    use crate::plugin::PartRingSource;
    use crate::{Role, RoleVariant};

    let mut rings = crate::style::PartRingSources::default();
    for (row, role) in rings.iter_mut().zip(Role::all()) {
        for (slot, variant) in row.iter_mut().zip(crate::roles::VARIANTS) {
            let checked = matches!(role, Role::Checkbox | Role::Radio)
                && matches!(
                    variant,
                    RoleVariant::Selected | RoleVariant::SelectedDisabled
                );
            let extra = if checked {
                WidgetState::CHECKED
            } else {
                WidgetState::NONE
            };
            let at = [WidgetState::FOCUSED, WidgetState::FOCUS_VISIBLE];
            for (ring, focus) in slot.iter_mut().zip(at) {
                let by_pointer = focus == WidgetState::FOCUSED;
                if let Some((part, homes, corners)) = focus_container(r, *role, focus | extra) {
                    let [pointer, keyboard] = &homes;
                    let homes = if by_pointer { pointer } else { keyboard };
                    let [pointer, keyboard] = corners;
                    let corners = if by_pointer { pointer } else { keyboard };
                    ring.whole = own_ring_source(r, &part, homes, (true, Some(corners)), notes);
                    if !crate::plugin::holds_others(*role) {
                        ring.part = PartRingSource::None;
                    }
                }
                let Some((part, homes)) = focus_part(r, *role, focus | extra)
                    .filter(|(part, _)| part.stated.contains(PartStated::FOCUS))
                else {
                    continue;
                };
                let [pointer, keyboard] = &homes;
                let homes = if by_pointer { pointer } else { keyboard };
                let lined = *role == Role::Expander;
                ring.part = own_ring_source(r, &part, homes, (lined, None), notes)
                    .map_or(PartRingSource::None, PartRingSource::Ring);
            }
        }
    }
    rings
}

/// What `text_area.field` states of its own ring, asked at `FOCUSED` for a focus that followed no
/// key press and at `FOCUS_VISIBLE` for one that did, as a role's part's ([`part_ring_sources`]).
fn area_ring_sources(
    r: &ResolvedTheme,
    notes: &mut Vec<Note>,
) -> [crate::plugin::PartRingSource; 2] {
    use crate::plugin::PartRingSource;
    const HOMES: [RingHomes; 2] = part_ring_homes!("text_area.field");
    let [pointer, keyboard] = &HOMES;
    [
        (WidgetState::FOCUSED, pointer),
        (WidgetState::FOCUS_VISIBLE, keyboard),
    ]
    .map(|(state, homes)| {
        let part = r.text_area.field(state);
        if !part.stated.contains(PartStated::FOCUS) {
            return PartRingSource::Global;
        }
        own_ring_source(r, &part, homes, (false, None), notes)
            .map_or(PartRingSource::None, PartRingSource::Ring)
    })
}

/// The `ring` of an editable combo box's field where the theme states one,
/// `combo_box.edit_focus` (kde-more.md K948), and of its arrow, `combo_box.edit_arrow_focus`
/// (gnome-rows.md GN-92.28), its fields' `homes`, shown as its own trigger says for a focus that
/// followed a key press and for one that did not: the ring where egui can draw it, none and a
/// [`Note::Unmapped`] at its home where it cannot, as a part's own ring ([`part_ring_sources`]).
/// `None` where the theme states none: the field then takes the plain combo box's part's ring,
/// as the model's `ComboBoxWidget::edit_focus` says, and the arrow the field's.
fn edit_ring_source(
    r: &ResolvedTheme,
    ring: Option<&FocusIndicator>,
    homes: &RingHomes,
    notes: &mut Vec<Note>,
) -> Option<crate::plugin::PartRingSource> {
    use crate::plugin::PartRingSource;
    let ring = ring?;
    Some(match &ring.stroke {
        Stroke::Complex(_) => {
            push_note(
                notes,
                Note::Unmapped {
                    path: homes.stroke_width,
                },
            );
            PartRingSource::None
        }
        _ => match indicator_source(r, ring, homes) {
            Ok(src) => PartRingSource::Ring(src),
            Err(Unmapped(path)) => {
                push_note(notes, Note::Unmapped { path });
                PartRingSource::None
            }
        },
    })
}

/// [`FocusRingSource`] of the 0.8.0 model: the ring's stroke where it is one stroke of one
/// colour (a stroke stated as none is a zero width, no ring; a per-side one gives no ring, as
/// [`super::focus_ring_width`] cannot map it), its offset, its trigger, and where the theme
/// states them its offset at the sides (`offset_sides`), the second ring inside it
/// (`inner_stroke`), the corners of the line the offset places (`corners`), its time after
/// the last key press (`timeout_ms`) and the ways it comes and goes (`transition`,
/// `exit_transition`, `travel`). The plugin strokes the ring outward from the widget's edge grown by the
/// offset and the second ring inward from it (0.8.0 spec §2, `FocusIndicator`); a continuous curve
/// is drawn as the circular corner of its radius (0.8.0 spec §10, rule 2).
///
/// # Errors
///
/// [`Unmapped`] `focus_ring.kind` where the indicator is not a ring (a fill, an underline),
/// which the plugin's ring cannot draw, `focus_ring.inner_stroke` where the second ring is
/// stated per side, and `focus_ring.corners` where the corners are concentric, which needs
/// the container's radius.
pub(crate) fn focus_ring_source(r: &ResolvedTheme) -> Mapped<FocusRingSource> {
    indicator_source(r, &r.focus_ring, &GLOBAL_RING)
}

/// [`focus_ring_source`] of the indicator `ring` of `r`, the homes of its fields `homes`: the global
/// ring's, or a part's own.
///
/// # Errors
///
/// As [`focus_ring_source`], at `homes`.
fn indicator_source(
    r: &ResolvedTheme,
    ring: &FocusIndicator,
    homes: &RingHomes,
) -> Mapped<FocusRingSource> {
    if ring.kind != FocusKind::Ring {
        return Err(Unmapped(homes.kind));
    }
    let (color, width) = match &ring.stroke {
        Stroke::None => (None, Some(0.0)),
        Stroke::Uniform { color, width, .. } => (Some(rgba(*color)), Some(*width)),
        _ => (None, None),
    };
    let inner = match &ring.inner_stroke {
        Stroke::None => None,
        Stroke::Uniform { color, width, .. } => Some((rgba(*color), (*width, homes.inner_width))),
        _ => return Err(Unmapped(homes.inner_stroke)),
    };
    let corners = match ring.corners {
        None => None,
        Some(stated) => Some(stated_corners(stated.radius).ok_or(Unmapped(homes.corners))?),
    };
    Ok(FocusRingSource {
        color,
        width: width.map(|v| (v, homes.stroke_width)),
        offset: Some((ring.offset, homes.offset)),
        sides: ring.offset_sides.map(|v| (v, homes.offset_sides)),
        keyboard_only: ring.trigger == Some(FocusTrigger::KeyboardOnly),
        inner,
        corners,
        corners_path: homes.corners,
        around: None,
        timeout_ms: ring.timeout_ms,
        travel: ring
            .travel
            .map(|travel| ([travel.outer, travel.inner], homes.travel)),
        motion: crate::Motion::of(r, ring.transition, homes.transition),
        exit: crate::Motion::of(r, ring.exit_transition, homes.exit_transition),
    })
}

/// The corners of a ring, or of the part it goes round, as the plugin lays them; `None` for
/// concentric ones, which need the radius of what holds the part.
fn stated_corners(radius: CornerRadius) -> Option<crate::plugin::RingCorners> {
    use crate::plugin::RingCorners;

    Some(match radius {
        CornerRadius::None => RingCorners::Radii([0.0; 4]),
        CornerRadius::Uniform(v) => RingCorners::Radii([v; 4]),
        CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        } => RingCorners::Radii([top_left, top_right, bottom_right, bottom_left]),
        CornerRadius::Pill => RingCorners::Pill,
        _ => return None,
    })
}
