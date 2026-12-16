//! [`RadioButton`]: egui's radio button, its dot the theme's size.

use native_theme_egui::convert::{clamp_length, unit_interval};
use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    PartStated, PartStyle, ResolvedTheme as NtResolvedTheme, Stroke as NtStroke, StrokeAlign,
    StyleQuery, TextStated, WidgetState,
};
use native_theme_egui::{Note, Role, ThemeAtlas};
use native_theme_egui::{stroke_color_of, stroke_width_of, text_color_of};

use crate::indicator::{self, Indicator, Outline};
use crate::parts::Parts;
use crate::{focus_line, keys, look, reads, scope};

/// egui's radio dot is a circle of radius `small_icon_rect.width() / 3.0`
/// (`egui/src/widgets/radio_button.rs:101`), `small_icon_rect` being `Spacing::icon_width_inner`
/// square (`egui/src/style.rs:477-478`): the divisor, egui's own.
const EGUI_DOT_DIVISOR: f32 = 3.0;

/// A radio button: egui's own in the `Role::Checkbox` scope overlaid with the
/// theme's `radio` widget tokens (indicator size, dot diameter, colours, and
/// disabled opacity).
///
/// **Tier W.** Wraps `egui::RadioButton` in the `Role::Checkbox` scope
/// (`Selected`, `Disabled`, or `SelectedDisabled` as appropriate), laying over
/// that cell, each where the theme states it: `radio.indicator`'s width, and
/// its fill and stroke at rest, hovered and pressed; `radio.dot`'s diameter
/// (through this radio's `icon_width_inner`, which egui's check box shares) and
/// its checked fill; `radio.label`'s colour; `radio.label_gap`; and
/// `radio.disabled_opacity` (a disabled radio is faded as one widget over
/// [`Self::backdrop`]). The circle's outline lies inside the indicator's
/// width. Layout, interaction, and accessibility (`Role::RadioButton`) remain
/// egui's.
///
/// Where the theme states how the circle changes between its states
/// (`radio.indicator`'s transition or fades, `checked_fill_alpha`,
/// `hover_line_over`), egui's circle and dot are made transparent and painted
/// here, in the passes [`FlagFades::indicator_passes`] gives: the dot grows and
/// fades in as the radio is chosen, and leaves the same way back. A focus line
/// under the label (`radio.container`'s `FocusKind::Underline`) is painted here
/// too, cut to the widget's rectangle, by the fades that part states.
///
/// [`FlagFades::indicator_passes`]: native_theme_egui::FlagFades::indicator_passes
///
/// Like egui's `RadioButton`, it holds no mutable state: check
/// `Response::clicked()` to update your selection.
///
/// With no atlas installed, it renders plain `egui::RadioButton`.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct RadioButton {
    checked: bool,
    text: egui::WidgetText,
    enabled: bool,
    backdrop: Option<egui::Color32>,
}

impl RadioButton {
    /// A radio button, `checked` or not, labelled `text`.
    pub fn new(checked: bool, text: impl Into<egui::WidgetText>) -> Self {
        Self {
            checked,
            text: text.into(),
            enabled: true,
            backdrop: None,
        }
    }

    /// `false` shows the disabled radio button faded by
    /// `radio.disabled_opacity` as one widget over [`Self::backdrop`], and
    /// ignores input.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The colour beneath the radio button, used when fading a disabled
    /// control as one widget; defaults to `colors.window.background`.
    pub fn backdrop(mut self, backdrop: egui::Color32) -> Self {
        self.backdrop = Some(backdrop);
        self
    }
}

/// Where egui's `RadioButton` painted its circle, its dot and its label
/// (`egui/src/widgets/radio_button.rs`): its icon atom `Spacing::icon_width` wide at the start
/// of its row, the circle and the dot `Spacing::icon_rectangles` of that atom, the dot a third
/// of the inner one in radius, the label `Spacing::icon_spacing` after the atom.
fn radio_parts(
    ui: &egui::Ui,
    response: &egui::Response,
    checked: bool,
    label: egui::Vec2,
) -> Parts {
    let rect = response.rect;
    let atom = egui::Rect::from_x_y_ranges(
        rect.left()..=rect.left() + ui.spacing().icon_width,
        rect.y_range(),
    );
    let (small, big) = ui.spacing().icon_rectangles(atom);
    let mut parts = Parts::default();
    parts.push("indicator", big);
    if checked {
        let radius = small.width() / EGUI_DOT_DIVISOR;
        parts.push(
            "dot",
            egui::Rect::from_center_size(small.center(), egui::Vec2::splat(radius + radius)),
        );
    }
    parts.push(
        "label",
        crate::parts::text_after(atom, ui.spacing().icon_spacing, label),
    );
    parts
}

/// One state of a radio of a 0.8.0 theme, laid over the scope's entry for it: each value where
/// the theme states it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Entry {
    /// `radio.indicator`'s fill: the circle, `bg_fill`.
    pub(crate) fill: Option<egui::Color32>,
    /// `radio.indicator`'s stroke width, 0 for a stroke stated as none: `bg_stroke.width`.
    pub(crate) stroke_width: Option<f32>,
    /// `radio.indicator`'s stroke colour and where it lies: `bg_stroke.color`.
    pub(crate) stroke: Option<(egui::Color32, StrokeAlign)>,
    /// `radio.dot`'s fill, checked: the dot, which egui paints in `fg_stroke.color`
    /// (`egui/src/widgets/radio_button.rs`).
    pub(crate) dot: Option<egui::Color32>,
}

/// What a radio of a 0.8.0 theme lays over the check box's cell its scope opens: its own homes
/// in place of the check box's, so a theme that styles the radio unlike the check box draws it
/// so.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Over {
    /// At rest: the scope's `inactive` entry.
    pub(crate) rest: Entry,
    /// Hovered: its `hovered` entry.
    pub(crate) hovered: Entry,
    /// Pressed: its `active` entry.
    pub(crate) pressed: Entry,
    /// `radio.label`'s colour, at rest: the label, on `override_text_color`, as the cell
    /// letters the check box's.
    pub(crate) label: Option<egui::Color32>,
    /// `radio.disabled_opacity`: the scope's `disabled_alpha`.
    pub(crate) disabled_opacity: Option<f32>,
}

impl Over {
    /// The radio of `r`, `checked` or not, `disabled` or not, at rest, hovered and pressed. A
    /// hovered or pressed value is read where the theme states it for that state (the part
    /// queried with the state's flag alone, or at its own state asking the flag, spec §2,
    /// `from_state`, the two queries); else it is taken as the connector takes an unstated
    /// state (spec §10, rule 0): egui's own where egui's own entries change it between rest and
    /// that state, else the radio's at rest. A disabled radio's values, its label's colour
    /// among them, are read where the theme states them for `DISABLED` by the same two queries,
    /// the scope's disabled cell elsewhere (its disabled colours, faded as egui fades a
    /// disabled widget).
    pub(crate) fn of(r: &NtResolvedTheme, checked: bool, disabled: bool) -> Self {
        Self::noted(r, checked, disabled, &mut Vec::new())
    }

    /// [`Self::of`], with a [`Note::Unmapped`] in `unmapped` at each fill's home the
    /// theme states as layers that are all gradients, read as unstated ([`reads::fill`]).
    pub(crate) fn noted(
        r: &NtResolvedTheme,
        checked: bool,
        disabled: bool,
        unmapped: &mut Vec<Note>,
    ) -> Self {
        let radio = &r.radio;
        let mut base = WidgetState::NONE;
        if checked {
            base |= WidgetState::CHECKED;
        }
        if disabled {
            base |= WidgetState::DISABLED;
        }
        // Each read at `base | state` asking `rule`, where the theme states it for `rule` (`NONE`:
        // always): the part queried with `rule` alone, or that query, has the bit (spec §2,
        // `from_state`, the two queries); `homes` the indicator's and the dot's fills there.
        let mut entry = |state: WidgetState,
                         rule: WidgetState,
                         homes: (&'static str, &'static str)| {
            let indicator = radio.indicator(StyleQuery::new(base | state).asking(rule));
            let dot = radio.dot(StyleQuery::new(base | state | WidgetState::CHECKED).asking(rule));
            let (ruled_dot, ruled) = (radio.dot(rule), radio.indicator(rule));
            let at = |alone: &PartStyle, own: &PartStyle, bit: PartStated| {
                rule == WidgetState::NONE
                    || alone.from_state.contains(bit)
                    || own.from_state.contains(bit)
            };
            let stroke = match (&indicator.stroke.prevailing(), stroke_color_of(&indicator)) {
                (NtStroke::Uniform { align, .. }, Some(colour)) => Some((colour, *align)),
                _ => None,
            };
            let (fill_home, dot_home) = homes;
            Entry {
                fill: if at(&ruled, &indicator, PartStated::FILL) {
                    reads::fill(&indicator, fill_home, unmapped)
                } else {
                    None
                },
                stroke_width: at(&ruled, &indicator, PartStated::STROKE)
                    .then(|| stroke_width_of(&indicator))
                    .flatten(),
                stroke: at(&ruled, &indicator, PartStated::STROKE)
                    .then_some(stroke)
                    .flatten(),
                // An unchecked radio paints no dot, but egui letters a label with no colour of
                // its own in the entry's `fg_stroke` (egui 0.37.0 `src/widgets/radio_button.rs`,
                // `fallback_text_color = visuals.text_color()`; `WidgetVisuals::text_color` is
                // `fg_stroke.color`, `src/style.rs`), so it takes no checked dot's colour.
                dot: if checked && at(&ruled_dot, &dot, PartStated::FILL) {
                    reads::fill(&dot, dot_home, unmapped)
                } else {
                    None
                },
            }
        };
        let (none, off) = (WidgetState::NONE, WidgetState::DISABLED);
        let (hover, press) = (WidgetState::HOVER, WidgetState::PRESSED);
        let (rest, hovered, pressed) = match (disabled, checked) {
            (true, false) => (
                entry(
                    none,
                    off,
                    (
                        "radio.indicator(DISABLED).fill",
                        "radio.dot(DISABLED|CHECKED).fill",
                    ),
                ),
                Entry::default(),
                Entry::default(),
            ),
            (true, true) => (
                entry(
                    none,
                    off,
                    (
                        "radio.indicator(DISABLED|CHECKED).fill",
                        "radio.dot(DISABLED|CHECKED).fill",
                    ),
                ),
                Entry::default(),
                Entry::default(),
            ),
            (false, false) => (
                entry(
                    none,
                    none,
                    ("radio.indicator(NONE).fill", "radio.dot(CHECKED).fill"),
                ),
                entry(
                    hover,
                    hover,
                    (
                        "radio.indicator(HOVER).fill",
                        "radio.dot(HOVER|CHECKED).fill",
                    ),
                ),
                entry(
                    press,
                    press,
                    (
                        "radio.indicator(PRESSED).fill",
                        "radio.dot(PRESSED|CHECKED).fill",
                    ),
                ),
            ),
            (false, true) => (
                entry(
                    none,
                    none,
                    ("radio.indicator(CHECKED).fill", "radio.dot(CHECKED).fill"),
                ),
                entry(
                    hover,
                    hover,
                    (
                        "radio.indicator(HOVER|CHECKED).fill",
                        "radio.dot(HOVER|CHECKED).fill",
                    ),
                ),
                entry(
                    press,
                    press,
                    (
                        "radio.indicator(PRESSED|CHECKED).fill",
                        "radio.dot(PRESSED|CHECKED).fill",
                    ),
                ),
            ),
        };
        let label_at = radio.label(StyleQuery::new(base).asking(off));
        let label = (!disabled
            || radio.label(off).from_state.contains(TextStated::COLOR)
            || label_at.from_state.contains(TextStated::COLOR))
        .then(|| text_color_of(&label_at))
        .flatten();
        Self {
            rest,
            hovered,
            pressed,
            label,
            disabled_opacity: radio.disabled_opacity,
        }
    }

    /// Lay the radio over the scope's entries, before it is faded. `stock` is egui's own entries
    /// for the scheme. A translucent stroke laid inside or across the circle's edge is
    /// composited over the entry's fill, as the connector hands egui the check box's
    /// (`native-theme-egui`, `style::line`): egui ends the circle's fill where its stroke
    /// begins.
    fn lay(&self, visuals: &mut egui::Visuals, stock: &egui::style::Widgets) {
        if let Some(label) = self.label {
            visuals.override_text_color = Some(label);
        }
        if let Some(opacity) = self.disabled_opacity.filter(|o| o.is_finite()) {
            visuals.disabled_alpha = unit_interval(opacity);
        }
        let Self {
            rest,
            hovered,
            pressed,
            ..
        } = *self;
        let w = &mut visuals.widgets;
        let stock_rest = &stock.inactive;
        for (entry, state, own) in [
            (&mut w.inactive, rest, stock_rest),
            (&mut w.hovered, hovered, &stock.hovered),
            (&mut w.active, pressed, &stock.active),
        ] {
            if let Some(fill) = pick(state.fill, rest.fill, stock_rest.bg_fill, own.bg_fill) {
                entry.bg_fill = fill;
            }
            if let Some(width) = pick(
                state.stroke_width,
                rest.stroke_width,
                stock_rest.bg_stroke.width,
                own.bg_stroke.width,
            ) {
                entry.bg_stroke.width = width;
            }
            let own_line =
                |e: &egui::style::WidgetVisuals| (e.bg_stroke.color, StrokeAlign::Outside);
            if let Some((colour, align)) = pick(
                state.stroke,
                rest.stroke,
                own_line(stock_rest),
                own_line(own),
            ) {
                entry.bg_stroke.color = laid_over(colour, align, entry.bg_fill);
            }
            if let Some(dot) = pick(
                state.dot,
                rest.dot,
                stock_rest.fg_stroke.color,
                own.fg_stroke.color,
            ) {
                entry.fg_stroke.color = dot;
            }
        }
    }
}

/// One property of a state's entry: as `stated`; where it is unstated and the radio states it
/// at rest (`at_rest`), egui's own value for the state where egui's own entries change it
/// between rest (`own_rest`) and that state (`own_state`), else the radio's at rest; `None`,
/// the scope's, where the radio states neither.
fn pick<T: PartialEq>(
    stated: Option<T>,
    at_rest: Option<T>,
    own_rest: T,
    own_state: T,
) -> Option<T> {
    stated.or_else(|| {
        at_rest.map(|at_rest| {
            if own_state == own_rest {
                at_rest
            } else {
                own_state
            }
        })
    })
}

/// A stroke's colour as egui is handed it over `fill`: as stated where it is opaque or lies
/// outside the fill; else composited over `fill` (inside it) or over `fill` at half its alpha
/// (centred on its edge), as the connector's `Line::over` hands egui a part's stroke, by the
/// specification's clause for a toolkit that paints the background under the whole border
/// (`docs/archive/v0.8.0-spec.md` §2, stroke alignment, "Contract for connectors").
fn laid_over(colour: egui::Color32, align: StrokeAlign, fill: egui::Color32) -> egui::Color32 {
    if colour.a() == u8::MAX {
        return colour;
    }
    match align {
        StrokeAlign::Inside => fill.blend(colour),
        StrokeAlign::Center => fill.gamma_multiply(0.5).blend(colour),
        _ => colour,
    }
}

/// The colours a radio button reads of a theme, every colour read in one place, so the crate's
/// colour-leaf coverage test sees the widget's reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Look {
    /// `colors.window.background`: the colour faded over where no backdrop is given; `None`,
    /// egui's own fade of a disabled widget.
    pub(crate) background: Option<egui::Color32>,
}

impl Look {
    /// The colours of a radio button of a 0.8.0 theme: the window's background
    /// (`colors.window.background`), where stated.
    pub(crate) fn of(r: &NtResolvedTheme) -> Self {
        Self {
            background: reads::window_background(r),
        }
    }
}

/// The sizes a radio button reads of a theme, each `None` where egui's own stays.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Geometry {
    /// `radio.dot(NONE)`'s minimum width: the dot.
    pub(crate) dot: Option<f32>,
    /// `radio.indicator(NONE)`'s minimum width: the circle.
    pub(crate) width: Option<f32>,
    /// The space between the circle and the label; `None`, the cell's `icon_spacing`.
    pub(crate) label_gap: Option<f32>,
}

impl Geometry {
    /// The sizes of a radio button of a 0.8.0 theme: `radio.dot` and `radio.indicator`'s
    /// minimum widths at rest and `radio.label_gap`, each where stated and finite.
    pub(crate) fn of(r: &NtResolvedTheme) -> Self {
        let [dot, _] = r.radio.dot(WidgetState::NONE).min_size;
        let [width, _] = r.radio.indicator(WidgetState::NONE).min_size;
        Self {
            dot: dot.and_then(scope::length),
            width: width.and_then(scope::length),
            label_gap: scope::length(r.radio.label_gap),
        }
    }
}

/// egui's radio button, `checked` or not, its text `text` taking `label`, added to `ui` as widget
/// `id`, and its parts recorded. Where the theme `r` states how its indicator is painted or how
/// it changes ([`indicator::stated`]), the circle and the dot are painted here, at `state`,
/// `ground` the colour under the radio button; else they are egui's.
fn add_circle(
    ui: &mut egui::Ui,
    id: egui::Id,
    (checked, text, label): (bool, egui::WidgetText, egui::Vec2),
    (r, state, ground): (&NtResolvedTheme, WidgetState, Option<egui::Color32>),
) -> egui::Response {
    let radio = &r.radio;
    let rest = radio.indicator(WidgetState::NONE);
    let stated = (radio.checked_fill_alpha, radio.hover_line_over);
    if !indicator::stated(&rest, stated) {
        let response = ui.add(egui::RadioButton::new(checked, text));
        radio_parts(ui, &response, checked, label).store(ui.ctx(), response.id);
        return response;
    }
    // the entry egui draws this pass's circle from (`egui/src/widgets/radio_button.rs`)
    let last = ui.ctx().read_response(id);
    let own = match &last {
        Some(last) => *ui.style().interact(last),
        None => ui.visuals().widgets.inactive,
    };
    indicator::hide(ui, own.text_color());
    let response = ui.add(egui::RadioButton::new(checked, text));
    let now = radio.indicator(state);
    let drawn = Indicator::of(ui.ctx(), id, r, (&rest, &now), state, stated);
    let parts = radio_parts(ui, &response, true, label);
    let (Some(circle), Some(dot)) = (parts.get("indicator"), parts.get("dot")) else {
        return response;
    };
    // the outer edge, the line inside it: egui's radius and its line outside that
    let radius = 0.5 * circle.width() + own.expansion + own.bg_stroke.width;
    let look = |state| indicator::look_of(ui, &radio.indicator(state), &own, ground);
    let outline = Outline::Circle(circle.center(), radius);
    drawn.paint(ui.painter(), outline, look);
    // both ways the dot grows and fades together, `c` of its radius at opacity `c` (kde-more.md
    // K179)
    let whole = 0.5 * dot.width();
    let dot_at = |radius: f32, opacity: Option<f32>| {
        let part = radio.dot(state | WidgetState::CHECKED);
        let own = egui::style::WidgetVisuals {
            bg_fill: own.fg_stroke.color,
            ..own
        };
        let (fill, _) = indicator::look_of(ui, &part, &own, ground);
        let fill = opacity.map_or(fill, |c| fill.gamma_multiply(c));
        ui.painter().circle_filled(dot.center(), radius, fill);
    };
    match drawn.check {
        Some(c) if c > 0.0 => dot_at(whole * c, Some(c)),
        None if checked => dot_at(whole, None),
        _ => {}
    }
    radio_parts(ui, &response, checked, label).store(ui.ctx(), response.id);
    response
}

impl egui::Widget for RadioButton {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let RadioButton {
            checked,
            text,
            enabled,
            backdrop,
        } = self;
        let Some(atlas) = ThemeAtlas::from_ctx(ui.ctx()) else {
            return ui.add_enabled(enabled, egui::RadioButton::new(checked, text));
        };
        let read = atlas
            .resolved(ui.ctx())
            .map(|r| (Look::of(r), Geometry::of(r), r));
        let Some((look, geometry, r)) = read else {
            return scope::open_faded(ui, Role::Checkbox, checked, enabled, None, |ui| {
                ui.add(egui::RadioButton::new(checked, text))
            });
        };
        let Geometry {
            dot,
            width,
            label_gap,
        } = geometry;
        let ground = backdrop.or(look.background);
        let over = |ui: &mut egui::Ui, disabled: bool| {
            let stock = ui.ctx().theme().default_visuals().widgets;
            Over::of(r, checked, disabled).lay(ui.visuals_mut(), &stock);
        };
        scope::open_faded_with(ui, Role::Checkbox, checked, enabled, ground, over, |ui| {
            if let Some(gap) = label_gap {
                ui.spacing_mut().icon_spacing = gap;
            }
            if let Some(width) = width {
                ui.spacing_mut().icon_width = clamp_length(width);
            }
            if let Some(dot) = dot {
                ui.spacing_mut().icon_width_inner = clamp_length(EGUI_DOT_DIVISOR * 0.5 * dot);
            }
            // The circle's outline inside the indicator's width, as the check box's is: egui
            // gives the circle half the icon's width plus the state's `expansion` as its radius
            // (`egui/src/widgets/radio_button.rs`) and epaint strokes a circle outside its radius
            // (`epaint/src/tessellator.rs:1531`), so each state's expansion gives back its
            // stroke's width.
            let widgets = &mut ui.style_mut().visuals.widgets;
            for state in [
                &mut widgets.noninteractive,
                &mut widgets.inactive,
                &mut widgets.hovered,
                &mut widgets.active,
                &mut widgets.open,
            ] {
                state.expansion -= state.bg_stroke.width;
            }
            let galley = text.clone().into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                egui::FontSelection::Default,
            );
            let label = galley.size();
            let id = ui.next_auto_id();
            keys::add(ui, id, keys::Enter::Passes, |ui, press| {
                let last = ui.ctx().read_response(id);
                let mut held = WidgetState::PRESSED;
                if checked {
                    held |= WidgetState::CHECKED;
                }
                keys::lay(
                    &mut ui.visuals_mut().widgets,
                    last.as_ref(),
                    press,
                    |mut v| {
                        let part = r.radio.indicator(held);
                        if let Some(fill) = reads::fill_of(&part, "radio.indicator(PRESSED).fill")
                            .ok()
                            .flatten()
                        {
                            v.bg_fill = fill;
                            v.weak_bg_fill = fill;
                        }
                        if let Some(width) = reads::stroke_width_of(&part) {
                            // the circle keeps its outer edge: the line lies outside its radius
                            v.expansion += v.bg_stroke.width - width;
                            v.bg_stroke.width = width;
                        }
                        if let Some(colour) = reads::stroke_color_of(&part) {
                            v.bg_stroke.color = colour;
                        }
                        v
                    },
                );
                let mut state = look::pass_state(ui, id);
                if press.held {
                    state |= WidgetState::PRESSED;
                }
                if checked {
                    state |= WidgetState::CHECKED;
                }
                let response = add_circle(ui, id, (checked, text, label), (r, state, ground));
                // the focus line under the label
                let text = radio_parts(ui, &response, checked, label).get("label");
                if let Some(text) = text.filter(egui::Rect::is_positive) {
                    let one_row = galley.rows.len() == 1;
                    let text =
                        focus_line::text_box(&r.radio.label(WidgetState::NONE), text, one_row);
                    let part = |state| r.radio.container(state);
                    let rest = part(WidgetState::NONE);
                    let at = (text, focus_line::control_box(&rest, text, response.rect));
                    if let Some(line) = focus_line::shape(ui, id, r, part, state, at) {
                        ui.painter().add(line);
                    }
                }
                response
            })
        })
    }
}
