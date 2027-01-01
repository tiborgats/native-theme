//! The cores of the public [`crate::styles`] functions: each takes a source
//! struct the public function filled from the theme's homes and builds the
//! widget's style closure. iced's own classes `container::bordered_box`
//! (`container.rs:595-607`) and `button::subtle` (`button.rs:713-715`) are
//! left alone: they paint `background.weakest`, a pair iced invents with
//! `deviate(background, 0.03)` (`iced_core` theme/palette.rs:472, :482) that
//! no platform states.
//!
//! Upstream citations in this module are read at iced_widget 0.14.2 and
//! iced_core 0.14.0.

#[cfg(feature = "iced_aw")]
pub mod aw;

use iced_core::border::Radius;
use iced_core::theme::Theme;
use iced_core::{Background, Border, Color, Shadow};

use crate::mapping::ramp::Ramp;

// Every widget module of `iced_widget` shares its name with the helper
// function that builds that widget, and these functions share it too, so each
// one imports its own `Status` and `Style` locally rather than the module.

/// Composite `layer` over `base` using straight-alpha Porter-Duff source-over
/// in sRGB, so the result covers `layer.a + base.a × (1 − layer.a)`
/// ([`native_theme::Color::composite_over`]).
///
/// The platform states a widget's hover and pressed colours as layers it
/// paints over the widget's own fill, while iced replaces the fill per state,
/// so the styles flatten the layer onto the fill with this; an application
/// drawing a layered state of its own matches them through it. `base` is not
/// assumed opaque: an opaque `layer` (or any layer over a transparent `base`)
/// returns `layer` unchanged, and a transparent `layer` returns `base`.
#[must_use]
pub fn composite_over(layer: Color, base: Color) -> Color {
    if layer.a >= 1.0 {
        return layer;
    }
    if layer.a <= 0.0 {
        return base;
    }
    if base.a <= 0.0 {
        return layer;
    }
    let native_theme::Color { r, g, b, a } =
        native_theme::Color::new(layer.r, layer.g, layer.b, layer.a)
            .composite_over(native_theme::Color::new(base.r, base.g, base.b, base.a));
    Color { r, g, b, a }
}

/// `color` as a disabled widget shows it, faded by the widget's
/// `disabled_opacity`.
///
/// A platform dims a disabled widget by its disabled colours or by fading the
/// whole widget, and the data makes the one it does not use an identity
/// (`docs/platform-facts.md` §2.1.6: 1.0 on KDE and Windows, no disabled
/// colours of its own on GNOME). A theme may state both (ios-13), so a style
/// fades only a part whose disabled look is the one at rest: each part is
/// dimmed once. iced has
/// no widget opacity: each colour a disabled style emits has its alpha
/// multiplied by the opacity instead. A non-finite opacity fades nothing.
pub(crate) fn faded(color: Color, opacity: f32) -> Color {
    let opacity = if opacity.is_finite() {
        opacity.clamp(0.0, 1.0)
    } else {
        1.0
    };
    Color {
        a: color.a * opacity,
        ..color
    }
}

/// One colour of a disabled control faded as one widget over `ground`, the
/// opaque colour under the control: `color` composited over `under`, the part
/// it is painted on (`ground` itself, or a fill already composited over it),
/// then [`faded`] by `opacity` and composited over `ground`.
///
/// libadwaita fades a disabled switch or check box as a whole,
/// `filter: Opacity(var(--disabled-opacity))` (`docs/platform-facts.md`
/// §2.1.6), so a thumb or a check mark keeps its colour on its fill and the
/// pair fades over the page; fading each colour on its own, as [`faded`]
/// does, would show the thumb through the faded track. Where the opacity is
/// 1, or not a number, the platform dims by colour alone and `color` is as
/// given.
pub(crate) fn faded_as_one(ground: Color, under: Color, color: Color, opacity: f32) -> Color {
    if !(opacity.is_finite() && opacity < 1.0) {
        return color;
    }
    composite_over(faded(composite_over(color, under), opacity), ground)
}

/// `color` of a part of a disabled control, `rest` its colour enabled:
/// [`faded_as_one`] over `ground` where the two are the same; another is the
/// one the theme states for the disabled part, which no opacity dims. Where
/// the theme states no opacity, `color` as given.
fn dimmed_as_one(
    (ground, under): (Color, Color),
    (color, rest): (Color, Color),
    opacity: Option<f32>,
) -> Color {
    match opacity {
        Some(opacity) if color == rest => faded_as_one(ground, under, color, opacity),
        _ => color,
    }
}

/// A border as a disabled widget shows it: its colour [`faded`].
fn faded_border(border: Border, opacity: f32) -> Border {
    Border {
        color: faded(border.color, opacity),
        ..border
    }
}

pub(crate) use crate::LineAlign;

/// A disabled button's `style` with its fill and its border [`faded`], its
/// label as given.
pub(crate) fn faded_body(
    style: iced_widget::button::Style,
    opacity: f32,
) -> iced_widget::button::Style {
    iced_widget::button::Style {
        background: style.background.map(|fill| match fill {
            Background::Color(fill) => Background::Color(faded(fill, opacity)),
            Background::Gradient(fill) => Ramp::of_iced(&fill)
                .mapped(|color| faded(color, opacity))
                .background(),
        }),
        border: faded_border(style.border, opacity),
        ..style
    }
}

/// A border's stroke colour as the theme states it, and where it lies; or
/// no stroke, which the theme states as none (`drawn` false).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Line {
    pub color: Color,
    pub align: LineAlign,
    pub drawn: bool,
}

impl Line {
    /// A stroke handed to iced as given.
    pub(crate) const fn outside(color: Color) -> Self {
        Self {
            color,
            align: LineAlign::Outside,
            drawn: true,
        }
    }

    /// No stroke: iced draws it 0 wide ([`Self::width`]), in iced's own
    /// border colour, which no width shows.
    pub(crate) fn none() -> Self {
        Self {
            drawn: false,
            ..Self::outside(Border::default().color)
        }
    }

    /// The width iced draws this stroke at, of the width the border states:
    /// none for no stroke.
    pub(crate) fn width(self, width: f32) -> f32 {
        if self.drawn { width } else { 0.0 }
    }

    /// The colour iced on wgpu is handed for this stroke on a widget it
    /// paints `fill` under (`crate::mapping`'s module doc): iced ends the fill at
    /// the border's inner edge, so an `Inside` stroke, which the theme lays
    /// over the fill, is the stroke composited over the fill, and a `Center`
    /// one is composited over the fill at half its alpha, the band's mean.
    /// An opaque or `Outside` stroke is as stated, and so is any stroke over
    /// no fill (a transparent `fill`). The specification's own rule:
    /// `docs/archive/v0.8.0-spec.md` §2, "Contract for connectors" ("on a
    /// toolkit of the second kind, the stroke over the fill for `Inside`, and
    /// the stroke over the fill at half its alpha for `Center`").
    pub(crate) fn over(self, fill: Color) -> Color {
        if self.color.a >= 1.0 {
            return self.color;
        }
        match self.align {
            LineAlign::Outside => self.color,
            LineAlign::Inside => composite_over(self.color, fill),
            LineAlign::Center => composite_over(
                self.color,
                Color {
                    a: fill.a / 2.0,
                    ..fill
                },
            ),
        }
    }
}

/// A border as the theme states it: the stroke, its width and its corners.
/// [`Outline::over`] gives the `Border` iced is handed over a fill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Outline {
    pub line: Line,
    pub width: f32,
    pub radius: Radius,
}

impl Outline {
    /// The border iced is handed on a widget it paints `fill` under.
    pub(crate) fn over(self, fill: Color) -> Border {
        Border {
            color: self.line.over(fill),
            width: self.line.width(self.width),
            radius: self.radius,
        }
    }

    /// The border iced is handed in a status: [`Self::over`] the fill
    /// painted, `stated` the state's own stroke where the theme states one,
    /// else each of the colour, the width and the radius by [`in_state`]
    /// against iced's own border at rest and in the status (`iced`).
    pub(crate) fn in_state(
        self,
        stated: Option<Line>,
        fill: Color,
        iced: (Border, Border),
    ) -> Border {
        match stated {
            Some(line) => self.with(Some(line)).over(fill),
            None => {
                let rest = self.over(fill);
                Border {
                    color: in_state(None, rest.color, (iced.0.color, iced.1.color)),
                    width: in_state(None, rest.width, (iced.0.width, iced.1.width)),
                    radius: in_state(None, rest.radius, (iced.0.radius, iced.1.radius)),
                }
            }
        }
    }

    /// This outline, its stroke [`faded`] by `opacity`.
    fn faded(self, opacity: f32) -> Self {
        Self {
            line: Line {
                color: faded(self.line.color, opacity),
                ..self.line
            },
            ..self
        }
    }

    /// This outline in `line`, a state's own stroke, where one is stated.
    pub(crate) fn with(self, line: Option<Line>) -> Self {
        Self {
            line: line.unwrap_or(self.line),
            ..self
        }
    }

    /// This outline in `stated`, a state's own stroke at its own width,
    /// where one is stated. iced lays a button out by its padding alone and
    /// draws the border on the button's bounds (iced_widget 0.14.2
    /// `src/button.rs`, `layout` and `draw`), so another width moves no
    /// content.
    pub(crate) fn with_state(self, stated: Option<StateLine>) -> Self {
        match stated {
            Some(StateLine { line, width }) => Self {
                line,
                width,
                ..self
            },
            None => self,
        }
    }
}

/// A border of which the theme may leave a property unstated: the stroke
/// with its width, and the corners, each `None` where unstated, which is
/// iced's own there (spec §10, rule 0); [`Self::or`] completes it with
/// iced's own border of the widget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PartOutline {
    pub stroke: Option<(Line, f32)>,
    pub radius: Option<Radius>,
}

impl PartOutline {
    /// This border, each property the theme leaves unstated `iced`'s.
    pub(crate) fn or(self, iced: Border) -> Outline {
        let (line, width) = self
            .stroke
            .unwrap_or((Line::outside(iced.color), iced.width));
        Outline {
            line,
            width,
            radius: self.radius.unwrap_or(iced.radius),
        }
    }
}

impl From<Outline> for PartOutline {
    fn from(outline: Outline) -> Self {
        Self {
            stroke: Some((outline.line, outline.width)),
            radius: Some(outline.radius),
        }
    }
}

/// One property of a widget in a status: `stated`, what the theme states
/// for the status's state, where it states it (its `from_state` bit set,
/// queried with that state's flag alone); else the toolkit's own treatment
/// of the state (spec §2, `from_state`), which is what iced's own style
/// function changes between rest and the status: iced's own value in the
/// status (`iced.1`) where it differs from iced's own at rest (`iced.0`),
/// and the theme's value at rest (`rest`) where iced makes no change.
pub(crate) fn in_state<T: PartialEq>(stated: Option<T>, rest: T, iced: (T, T)) -> T {
    match stated {
        Some(value) => value,
        None if iced.1 == iced.0 => rest,
        None => iced.1,
    }
}

/// The label of a flat button in `status`, a menu bar's title too: `stated`,
/// what the theme states for the status's state; where it states nothing,
/// under the pointer and pressed the label's own at rest (`rest`, iced's own
/// flat button's where unstated too), and disabled what iced's own changes
/// ([`in_state`]). Iced's `button::text` dims its label to 80 % under the
/// pointer, which no theme says of the label it states.
pub(crate) fn flat_label(
    stated: Option<Color>,
    rest: Option<Color>,
    theme: &Theme,
    status: iced_widget::button::Status,
) -> Color {
    use iced_widget::button::{Status, text};
    let own = |status| text(theme, status).text_color;
    let label = rest.unwrap_or(own(Status::Active));
    match status {
        Status::Disabled => in_state(stated, label, (own(Status::Active), own(status))),
        Status::Active | Status::Hovered | Status::Pressed => stated.unwrap_or(label),
    }
}

/// A pill's corners, half the shorter side, as iced rounds one: a radius
/// larger than any side, which both renderers clamp to half the shorter
/// side (iced_wgpu 0.14.0 `src/shader/quad/solid.wgsl`, `solid_vs_main`;
/// iced_tiny_skia 0.14.1 `src/engine.rs`, `draw_quad`), as iced rounds its
/// own pill, the scrollable's autoscroll overlay (iced_widget 0.14.2
/// `src/scrollable.rs`, fn default: `border::rounded(u32::MAX)`).
pub(crate) fn pill() -> Radius {
    Radius::from(u32::MAX)
}

/// The alpha iced's own button classes scale a disabled button's fill and
/// label by (iced_widget 0.14.2 `src/button.rs`, `fn disabled`:
/// `scale_alpha(0.5)`), its disabled look where a theme states no opacity.
pub(crate) const ICED_DISABLED_BUTTON_ALPHA: f32 = 0.5;

/// A disabled widget's border of `outline`, `rest` the outline at rest, over
/// its `fill`, `own` where that is another than at rest and so not faded:
/// a stroke other than at rest as stated, else [`faded`] by `opacity`.
fn disabled_border(
    (outline, rest): (Outline, Outline),
    (fill, own): (Color, bool),
    opacity: f32,
) -> Border {
    match (outline == rest, own) {
        (false, true) => outline.over(fill),
        (false, false) => outline.over(faded(fill, opacity)),
        (true, true) => outline.faded(opacity).over(fill),
        (true, false) => faded_border(outline.over(fill), opacity),
    }
}

/// A disabled button's fill, label and border, of the disabled `fill` and
/// `label` where the theme states them and the `idle` pair the button keeps
/// where it does not. Where the theme states a disabled `opacity`, each of
/// the three is dimmed once: one stated other than the theme's button's at
/// rest is drawn as stated, else it is faded by the opacity ([`faded`]), the
/// border its stroke over the fill, and the label as one with an opaque fill
/// that is faded too, over `ground`, the window's background
/// ([`faded_as_one`]). Where it states none, a disabled colour
/// it states is drawn as stated, and one it leaves to iced is faded as
/// iced's own classes fade a
/// disabled button, to [`ICED_DISABLED_BUTTON_ALPHA`]; the border is its
/// stroke over the fill so painted, which iced's classes leave as it is
/// (spec §10, rule 0). `other_gradient` is whether the disabled fill is not
/// the one at rest whatever their two colours are.
fn disabled_button(
    (fill, other_gradient): (Option<Color>, bool),
    idle: Color,
    label: Option<Color>,
    idle_label: Color,
    outline: Outline,
    (opacity, ground): (Option<f32>, Color),
    (rest_fill, rest_label, rest_outline): (Color, Color, Outline),
) -> (Color, Color, Border) {
    match opacity {
        Some(opacity) => {
            let own_fill = fill.is_some_and(|fill| other_gradient || fill != rest_fill);
            let own_label = label.is_some_and(|label| label != rest_label);
            let fill = fill.unwrap_or(idle);
            let label = label.unwrap_or(idle_label);
            (
                if own_fill { fill } else { faded(fill, opacity) },
                if own_label {
                    label
                } else if own_fill || fill.a < 1.0 {
                    faded(label, opacity)
                } else {
                    faded_as_one(ground, fill, label, opacity)
                },
                disabled_border((outline, rest_outline), (fill, own_fill), opacity),
            )
        }
        None => {
            let fill = fill.unwrap_or(idle.scale_alpha(ICED_DISABLED_BUTTON_ALPHA));
            let label = label.unwrap_or(idle_label.scale_alpha(ICED_DISABLED_BUTTON_ALPHA));
            (fill, label, outline.over(fill))
        }
    }
}

/// A state's fill as the theme states it, where the style lays it over the
/// fill under it: the state's whole fill, or no fill (a stated
/// `Paint::None`), which paints nothing in that state whatever lies under
/// it (spec §6, step 2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Layer {
    /// The fill the part shows in the state, painted as given, as its rest
    /// fill is: a translucent one over what lies under the part.
    Whole(Color),
    Nothing,
}

impl Layer {
    /// The fill painted where this layer lies over a fill under it: the
    /// whole fill, or nothing; neither is composited over what lies under
    /// it.
    pub(crate) fn over(self, _base: Color) -> Color {
        self.as_given()
    }

    /// The fill painted where this layer is painted as given.
    pub(crate) fn as_given(self) -> Color {
        match self {
            Self::Whole(color) => color,
            Self::Nothing => Color::TRANSPARENT,
        }
    }
}

/// The colour of a fill a style paints, which a stroke is composited over: a
/// gradient's halfway along, none where it paints nothing.
pub(crate) fn painted(background: Option<Background>) -> Color {
    match background {
        Some(Background::Color(color)) => color,
        Some(Background::Gradient(gradient)) => Ramp::of_iced(&gradient).middle(),
        None => Color::TRANSPARENT,
    }
}

/// A checked button's fill and label under the pointer and pressed: the
/// theme's answers for `CHECKED | HOVER` and `CHECKED | PRESSED`, each where
/// the theme states the checked fill or label for `CHECKED` alone (spec §10,
/// rule 0; spec §2, `from_state`). `None` is the checked one at rest.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CheckedStates {
    pub hover_background: Option<Color>,
    pub pressed_background: Option<Color>,
    pub hover_label: Option<Color>,
    pub pressed_label: Option<Color>,
}

impl CheckedStates {
    /// The checked fill in `status`: the hovered or the pressed one where
    /// set, else `rest`, the checked fill at rest.
    pub(crate) fn fill(
        &self,
        status: iced_widget::button::Status,
        rest: Option<Color>,
    ) -> Option<Color> {
        Self::in_status(status, rest, self.hover_background, self.pressed_background)
    }

    /// The checked label in `status`: the hovered or the pressed one where
    /// set, else `rest`, the checked label at rest.
    pub(crate) fn label(
        &self,
        status: iced_widget::button::Status,
        rest: Option<Color>,
    ) -> Option<Color> {
        Self::in_status(status, rest, self.hover_label, self.pressed_label)
    }

    fn in_status(
        status: iced_widget::button::Status,
        rest: Option<Color>,
        hovered: Option<Color>,
        pressed: Option<Color>,
    ) -> Option<Color> {
        use iced_widget::button::Status;
        match status {
            Status::Hovered => hovered.or(rest),
            Status::Pressed => pressed.or(rest),
            Status::Active | Status::Disabled => rest,
        }
    }
}

/// A state's own stroke and the width the theme states it at, none for no
/// stroke.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StateLine {
    pub line: Line,
    pub width: f32,
}

/// A checked button's stroke at rest, under the pointer, pressed and
/// disabled: each the theme's answer for `CHECKED`, `CHECKED | HOVER`,
/// `CHECKED | PRESSED` and `CHECKED | DISABLED` where it states the stroke
/// for the state by the spec's two queries (spec §2, `from_state`; spec §10,
/// rule 0a), at the width it states there. `None` is the unchecked button's
/// border in that status.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CheckedBorders {
    pub rest: Option<StateLine>,
    pub hover: Option<StateLine>,
    pub pressed: Option<StateLine>,
    pub disabled: Option<StateLine>,
}

impl CheckedBorders {
    /// The checked stroke in `status`, where stated.
    pub(crate) fn at(&self, status: iced_widget::button::Status) -> Option<StateLine> {
        use iced_widget::button::Status;
        match status {
            Status::Active => self.rest,
            Status::Hovered => self.hover,
            Status::Pressed => self.pressed,
            Status::Disabled => self.disabled,
        }
    }
}

/// What the button styles read from the theme. A hover or pressed fill or
/// label no rule states is `None`, and the button is then iced's own for
/// that status (spec §2, `from_state`), never the idle fill composited over
/// itself; the disabled look where the theme states no opacity is iced's
/// own too (spec §10, rule 0). A fill, a label or a border property at rest
/// the theme leaves unstated is `None`, iced's own class's at rest (spec
/// §10, rule 0).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ButtonSource {
    pub background: Option<Color>,
    pub hover_background: Option<Layer>,
    /// The pressed fill.
    pub active_background: Option<Layer>,
    pub disabled_background: Option<Color>,
    /// The fill of a disabled checked button where the theme states the
    /// disabled fill: its answer for `DISABLED | CHECKED`.
    pub checked_disabled_background: Option<Color>,
    /// Whether the disabled fill is another than at rest by its gradient,
    /// though the colours halfway along given for the two may be one; and
    /// so of a checked button's.
    pub other_disabled_gradient: bool,
    pub other_checked_disabled_gradient: bool,
    pub checked_background: Option<Color>,
    pub label: Option<Color>,
    pub hover_label: Option<Color>,
    pub active_label: Option<Color>,
    /// The disabled label where the theme states one.
    pub disabled_label: Option<Color>,
    pub checked_label: Option<Color>,
    /// A checked button's fill and label under the pointer and pressed.
    pub checked_states: CheckedStates,
    pub disabled_opacity: Option<f32>,
    pub border: PartOutline,
    /// The primary button's own border.
    pub primary_border: PartOutline,
    pub hover_border_color: Option<Line>,
    /// The border of a pressed button.
    pub pressed_border_color: Option<Line>,
    /// The primary button's own hovered and pressed borders.
    pub primary_hover_border_color: Option<Line>,
    pub primary_pressed_border_color: Option<Line>,
    /// The border of a disabled button where the theme states one for
    /// `DISABLED`, else the one at rest, faded.
    pub disabled_border_color: Option<Line>,
    /// The primary button's own disabled border.
    pub primary_disabled_border_color: Option<Line>,
    /// A checked button's border in each status.
    pub checked_borders: CheckedBorders,
    pub primary_background: Option<Color>,
    pub primary_label: Option<Color>,
    /// The primary button's own hovered and pressed fills and labels,
    /// where the theme states them for those states.
    pub primary_hover_background: Option<Layer>,
    pub primary_active_background: Option<Layer>,
    pub primary_hover_label: Option<Color>,
    pub primary_active_label: Option<Color>,
    /// The primary button's own disabled fill and label, and whether that
    /// fill is another than its own at rest by its gradient
    /// ([`other_disabled_gradient`](Self::other_disabled_gradient)).
    pub primary_disabled_background: Option<Color>,
    pub primary_disabled_label: Option<Color>,
    pub primary_other_disabled_gradient: bool,
    pub default_background: Option<Color>,
    pub default_label: Option<Color>,
    pub default_border_color: Option<Line>,
    /// The palette's background and text, which iced's primary family is
    /// generated against.
    pub window_background: Color,
    pub window_text: Color,
}

impl ButtonSource {
    /// The border a button shows in `status` over `fill`: under the pointer
    /// the hover stroke where the theme states one, pressed the pressed one,
    /// else [`Outline::in_state`] against `class`, the iced class the button
    /// replaces; the one at rest at rest and disabled. Each property of the
    /// border at rest the theme leaves unstated is `class`'s at rest.
    fn border_at(
        &self,
        theme: &Theme,
        status: iced_widget::button::Status,
        fill: Color,
        class: fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style,
    ) -> Border {
        use iced_widget::button::Status;
        let iced = (
            class(theme, Status::Active).border,
            class(theme, status).border,
        );
        let border = self.border.or(iced.0);
        match status {
            Status::Active | Status::Disabled => border.over(fill),
            Status::Hovered => border.in_state(self.hover_border_color, fill, iced),
            Status::Pressed => border.in_state(self.pressed_border_color, fill, iced),
        }
    }

    /// The fill, the label and the border at rest, each the theme leaves
    /// unstated iced's own neutral class's at rest (spec §10, rule 0).
    fn at_rest(&self, theme: &Theme) -> (Color, Color, Outline) {
        let own = iced_widget::button::secondary(theme, iced_widget::button::Status::Active);
        (
            self.background.unwrap_or(painted(own.background)),
            self.label.unwrap_or(own.text_color),
            self.border.or(own.border),
        )
    }

    /// The hovered and the pressed fill: each layer over the `idle` fill (a
    /// whole fill as it is, [`Layer::over`]). A
    /// layer `None` is a state the theme states no fill for, whose fill is
    /// then as [`in_state`] gives it against iced's own (spec §2,
    /// `from_state`; spec §10, rule 0).
    fn layered(&self, idle: Color) -> (Option<Color>, Option<Color>) {
        let over = |layer: Option<Layer>| layer.map(|layer| layer.over(idle));
        (over(self.hover_background), over(self.active_background))
    }

    /// The source of the primary button: its own fill and label at rest and
    /// disabled, and its own borders, in place of the plain ones.
    fn primary(self) -> Self {
        Self {
            background: self.primary_background,
            label: self.primary_label,
            disabled_background: self.primary_disabled_background,
            disabled_label: self.primary_disabled_label,
            other_disabled_gradient: self.primary_other_disabled_gradient,
            border: self.primary_border,
            hover_border_color: self.primary_hover_border_color,
            pressed_border_color: self.primary_pressed_border_color,
            disabled_border_color: self.primary_disabled_border_color,
            ..self
        }
    }
}

/// [`crate::styles::button`] of what it reads.
pub(crate) fn button_from(
    b: &ButtonSource,
) -> impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<> {
    use iced_widget::button::{Status, Style};

    let source = *b;
    let hovered_label = b.hover_label;
    let pressed_label = b.active_label;
    let opacity = b.disabled_opacity;

    move |theme, status| {
        let iced = Style::default();
        let (idle, label, outline) = source.at_rest(theme);
        let (hovered, pressed) = source.layered(idle);
        // Each of the fill, the label and the stroke the theme states
        // nothing for in a state is as [`in_state`] gives it against iced's
        // own neutral class.
        let own = (
            iced_widget::button::secondary(theme, Status::Active),
            iced_widget::button::secondary(theme, status),
        );
        let state = |fill: Option<Color>, text: Option<Color>, line: Option<Line>| {
            let background = in_state(
                fill.map(|fill| Some(Background::Color(fill))),
                Some(Background::Color(idle)),
                (own.0.background, own.1.background),
            );
            let text = in_state(text, label, (own.0.text_color, own.1.text_color));
            let border = outline.in_state(line, painted(background), (own.0.border, own.1.border));
            (background, text, border)
        };
        let (background, text_color, border) = match status {
            Status::Active => (Some(Background::Color(idle)), label, outline.over(idle)),
            Status::Hovered => state(hovered, hovered_label, source.hover_border_color),
            Status::Pressed => state(pressed, pressed_label, source.pressed_border_color),
            // A translucent disabled fill replaces the idle one and lets the
            // window through, so it is emitted as given rather than
            // composited.
            Status::Disabled => {
                let (fill, label, border) = disabled_button(
                    (source.disabled_background, source.other_disabled_gradient),
                    idle,
                    source.disabled_label,
                    label,
                    outline.with(source.disabled_border_color),
                    (opacity, source.window_background),
                    (idle, label, outline),
                );
                (Some(Background::Color(fill)), label, border)
            }
        };
        Style {
            background,
            text_color,
            border,
            shadow: iced.shadow,
            snap: iced.snap,
        }
    }
}

/// [`crate::styles::button_toggle`] of what it reads.
pub(crate) fn button_toggle_from(
    b: &ButtonSource,
    checked: bool,
) -> impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<> {
    use iced_widget::button::{Status, Style};

    let plain = button_from(b);
    let primary = button_primary_from(b);

    let source = *b;
    let opacity = b.disabled_opacity;

    move |theme, status| {
        let style = plain(theme, status);
        if !checked {
            return style;
        }
        // A checked fill the theme does not state is the primary button's
        // in the same status, fill and label, by which iced marks a chosen
        // button (spec §10, rule 0a; disabled, its pair at rest, faded below
        // as the checked pair is), a checked label the theme states laid
        // over it. A stated checked fill is lettered in the
        // checked label, else the label at rest (spec §10, rule 0a: "a
        // stated `CHECKED` fill is lettered in the stated `CHECKED` label,
        // else in the label at rest"). Under the pointer and pressed, a
        // checked fill and label the theme states are the state's
        // ([`CheckedStates`]).
        let (_, rest_label, outline) = source.at_rest(theme);
        let checked_states = source.checked_states;
        let checked_label = checked_states.label(status, source.checked_label);
        let (fill, label) = match checked_states.fill(status, source.checked_background) {
            Some(fill) => (fill, checked_label.unwrap_or(rest_label)),
            None => {
                let at = match status {
                    Status::Disabled => Status::Active,
                    _ => status,
                };
                let shown = primary(theme, at);
                (
                    painted(shown.background),
                    checked_label.unwrap_or(shown.text_color),
                )
            }
        };
        // A checked stroke the theme states for the status's state is drawn
        // over the fill at its own width (spec §10, rule 0a: "the function
        // draws what the theme states for the state"); where it states none,
        // the unchecked button's border in the status.
        let checked_line = source.checked_borders.at(status);
        let (background, text_color, border) = match status {
            Status::Active | Status::Hovered | Status::Pressed => (
                fill,
                label,
                match checked_line {
                    Some(stated) => outline.with_state(Some(stated)).over(fill),
                    None => source.border_at(theme, status, fill, iced_widget::button::secondary),
                },
            ),
            Status::Disabled => {
                let rest_line = checked_line.and(source.checked_borders.rest);
                let rest = (fill, rest_label, outline.with_state(rest_line));
                let outline = outline.with_state(checked_line);
                let opacity = (opacity, source.window_background);
                match source.disabled_background {
                    Some(_) => disabled_button(
                        (
                            source.checked_disabled_background,
                            source.other_checked_disabled_gradient,
                        ),
                        fill,
                        source.disabled_label,
                        rest_label,
                        outline,
                        opacity,
                        rest,
                    ),
                    None => {
                        disabled_button((None, false), fill, None, label, outline, opacity, rest)
                    }
                }
            }
        };
        Style {
            background: Some(Background::Color(background)),
            text_color,
            border,
            ..style
        }
    }
}

/// What [`crate::styles::toolbar_button`] reads of the toolbar: each
/// `toolbar.button(..)` and `toolbar.button_label(..)` value, `None` where
/// unstated.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ToolbarButtonSource {
    /// The fill at rest of a button that is off, where the theme states it
    /// (`toolbar.button(NONE)`); `None` is no fill.
    pub rest_background: Option<Color>,
    /// The fill of a disabled button, where the theme states it
    /// (`toolbar.button(DISABLED)`); `None` is no fill.
    pub disabled_background: Option<Color>,
    pub hover_background: Option<Layer>,
    pub active_background: Option<Layer>,
    pub checked_background: Option<Color>,
    /// The fill and the label of a checked button under the pointer and
    /// pressed, where the theme states a checked fill or label
    /// (`toolbar.button(CHECKED | HOVER)`, `(CHECKED | PRESSED)`, and their
    /// `toolbar.button_label`); `None` is the checked one at rest.
    pub checked_states: CheckedStates,
    /// The fill of a disabled checked button, where the theme states it
    /// (`toolbar.button(DISABLED | CHECKED)`); `None` is no fill.
    pub checked_disabled_background: Option<Color>,
    pub hover_border_color: Option<Line>,
    pub checked_border_color: Option<Line>,
    /// The outline of a pressed button that is off, where a rule states
    /// `toolbar.button(PRESSED)`'s stroke.
    pub pressed_border_color: Option<Line>,
    pub checked_hover_border_color: Option<Line>,
    pub checked_pressed_border_color: Option<Line>,
    /// The toolbar's own labels.
    pub labels: ToolbarLabels,
    /// The toolbar button's own outline.
    pub outline: ToolbarOutline,
}

/// A toolbar button's own outline on the 0.8.0 model (spec §5, the toolbar's
/// `button` part): at rest `toolbar.button(NONE)`'s stroke and corners, each
/// iced's own where unstated (spec §10, rule 0); in a state a rule states
/// the stroke for, that stroke's own width, else the width at rest.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ToolbarOutline {
    pub rest: PartOutline,
    pub hover_width: Option<f32>,
    pub pressed_width: Option<f32>,
    pub checked_width: Option<f32>,
    pub checked_hover_width: Option<f32>,
    pub checked_pressed_width: Option<f32>,
    /// A disabled button's stroke and its width, where a rule states it for
    /// `DISABLED` (`toolbar.button(DISABLED)`); `None` is the outline at rest.
    pub disabled: Option<StateLine>,
    /// A disabled checked button's stroke and its width, where the theme
    /// states it for `CHECKED` or for `DISABLED` (`toolbar.button(DISABLED |
    /// CHECKED)`); `None` is the outline at rest.
    pub checked_disabled: Option<StateLine>,
}

/// A toolbar button's labels on the 0.8.0 model: the label at rest where
/// the theme states it, each other state's where a rule states it for the
/// state; `None` is iced's own there (spec §10, rule 0). A checked button's
/// label under the pointer and pressed is
/// [`ToolbarButtonSource::checked_states`]'.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ToolbarLabels {
    pub rest: Option<Color>,
    pub hover: Option<Color>,
    pub pressed: Option<Color>,
    pub checked: Option<Color>,
    pub disabled: Option<Color>,
    /// A disabled checked button's, `toolbar.button_label(DISABLED |
    /// CHECKED)`'s, where a rule for `DISABLED` states one.
    pub checked_disabled: Option<Color>,
}

/// [`crate::styles::toolbar_button`] of what it reads.
pub(crate) fn toolbar_button_from(
    b: &ButtonSource,
    t: &ToolbarButtonSource,
    checked: bool,
) -> impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<> {
    use iced_widget::button::{Status, Style};

    // The layers are painted as given, each the state's whole fill. Where
    // the toolbar's source gives no layer for a state, the fill and the
    // label are as [`in_state`] gives them against iced's own neutral class
    // (spec §10, rule 0), the toolbar button's fill at rest being the one
    // the theme states, else none: transparent is iced's own neutral style,
    // which this starts from (iced_widget 0.14.2 `button.rs`, `impl Default
    // for Style`: `background: None`).
    let hovered = t.hover_background.map(Layer::as_given);
    let pressed = t.active_background.map(Layer::as_given);
    let rest = t.rest_background.unwrap_or(Color::TRANSPARENT);
    let disabled = t.disabled_background.unwrap_or(Color::TRANSPARENT);
    let checked_disabled = t.checked_disabled_background.unwrap_or(Color::TRANSPARENT);

    let disabled_opacity = b.disabled_opacity;

    let t = *t;
    let primary = button_primary_from(b);

    move |theme, status| {
        let iced = Style::default();
        // The toolbar button's own outline, what it leaves unstated iced's
        // own neutral class's.
        let own = t.outline;
        let outline = own
            .rest
            .or(iced_widget::button::secondary(theme, Status::Active).border);
        let (hover_width, pressed_width, checked_width, checked_hover_width, checked_pressed_width) = (
            own.hover_width,
            own.pressed_width,
            own.checked_width,
            own.checked_hover_width,
            own.checked_pressed_width,
        );
        let disabled_stroke = own.disabled;
        let checked_disabled_stroke = own.checked_disabled;
        // The toolbar's own labels, an unstated label at rest iced's own
        // neutral class's, and a checked button's under the pointer and
        // pressed the state's where a rule states the checked label.
        let l = t.labels;
        let label = l
            .rest
            .unwrap_or_else(|| iced_widget::button::secondary(theme, Status::Active).text_color);
        let (hover_label, active_label, checked_label, disabled_label) = (
            l.hover,
            l.pressed,
            t.checked_states.label(status, l.checked),
            l.disabled,
        );
        // A disabled label the theme leaves to iced is the label at rest, faded
        // by the theme's disabled opacity as `button_from` fades it, or as
        // iced's own classes fade it where the theme states no opacity.
        let disabled_label = disabled_label.unwrap_or(match disabled_opacity {
            Some(opacity) => faded(label, opacity),
            None => label.scale_alpha(ICED_DISABLED_BUTTON_ALPHA),
        });
        let state = |fill: Option<Color>, text: Option<Color>, status| {
            let own = (
                iced_widget::button::secondary(theme, Status::Active),
                iced_widget::button::secondary(theme, status),
            );
            (
                in_state(
                    fill,
                    rest,
                    (painted(own.0.background), painted(own.1.background)),
                ),
                in_state(text, label, (own.0.text_color, own.1.text_color)),
            )
        };
        let (hovered, hovered_label) = state(hovered, hover_label, Status::Hovered);
        let (pressed, pressed_label) = state(pressed, active_label, Status::Pressed);
        // A checked fill the theme does not state is the primary button's
        // in the same status, fill and label, a checked label the theme
        // states laid over it (disabled, the disabled pair below). A stated
        // checked fill is, under the pointer and pressed, the state's (spec
        // §10, rule 0: "what the theme states for the state is laid over"),
        // and is lettered in the checked label, else the label at rest (spec
        // §10, rule 0a: "a stated `CHECKED` fill is lettered in the stated
        // `CHECKED` label, else in the label at rest").
        let checked_fill = t.checked_states.fill(status, t.checked_background);
        let (fill, checked_label) = match (checked_fill, status) {
            (None, Status::Active | Status::Hovered | Status::Pressed) => {
                let shown = primary(theme, status);
                (
                    painted(shown.background),
                    checked_label.unwrap_or(shown.text_color),
                )
            }
            (Some(fill), _) => (fill, checked_label.unwrap_or(label)),
            (None, _) => (pressed, pressed_label),
        };
        let (background, text_color, line, width) = match (checked, status) {
            (false, Status::Active) => (rest, label, None, None),
            (false, Status::Hovered) => (hovered, hovered_label, t.hover_border_color, hover_width),
            (false, Status::Pressed) => (
                pressed,
                pressed_label,
                t.pressed_border_color,
                pressed_width,
            ),
            (true, Status::Active) => (fill, checked_label, t.checked_border_color, checked_width),
            (true, Status::Hovered) => (
                fill,
                checked_label,
                t.checked_hover_border_color,
                checked_hover_width,
            ),
            (true, Status::Pressed) => (
                fill,
                checked_label,
                t.checked_pressed_border_color,
                checked_pressed_width,
            ),
            (false, Status::Disabled) => (
                disabled,
                disabled_label,
                disabled_stroke.map(|s| s.line),
                disabled_stroke.map(|s| s.width),
            ),
            (true, Status::Disabled) => (
                checked_disabled,
                l.checked_disabled.unwrap_or(disabled_label),
                checked_disabled_stroke.map(|s| s.line),
                checked_disabled_stroke.map(|s| s.width),
            ),
        };
        let outline = Outline {
            width: width.unwrap_or(outline.width),
            ..outline
        };
        let border = outline.with(line).over(background);
        Style {
            background: Some(Background::Color(background)),
            text_color,
            border,
            shadow: iced.shadow,
            snap: iced.snap,
        }
    }
}

/// A button class the platform names but does not describe in every state:
/// `fill` and `label` are the idle pair it states, `class` is the iced class
/// this replaces.
///
/// The model gives the accent and the three status colors a fill and a label
/// and nothing else -- no hovered and no pressed variant of either -- and the
/// neutral `button.body(HOVER).fill` is not theirs to borrow: it is the neutral
/// button's hover colour, an opaque grey or tinted neutral on every one of the
/// seventeen presets, which would paint a hovered accent button in the neutral
/// button's hover colour. So
/// those two states follow the no-source
/// rule and come from `class` at run time, which derives them from the same
/// color through the palette; a label the theme leaves unstated is then the
/// text iced's palette pairs with that state's fill.
///
/// The border is the button's, not iced's `border::rounded(2)`
/// (`button.rs:739`), so such a button sits beside a native one instead of
/// beside a differently rounded one. Hovered and pressed, the border is
/// `button.body(HOVER).stroke.color` where the theme states one (a pressed button is
/// under the pointer); an iced button takes no keyboard focus (iced_widget
/// 0.14.2 `src/button.rs:257-273`), so `button.body(FOCUS_VISIBLE).stroke.color` has no
/// receiver. Disabled is the button's disabled pair
/// where the platform states a disabled fill, which it gives every button
/// class; where it states none it dims by opacity alone
/// (`docs/platform-facts.md` §2.1.6), and the class keeps its idle pair, faded
/// by `button.disabled_opacity`, the label as one with an opaque fill
/// ([`disabled_button`]). A fill, a label
/// or a border property at rest the theme leaves unstated (`None`) is
/// `class`'s at rest (spec §10, rule 0).
pub(crate) fn class_button(
    b: &ButtonSource,
    fill: Option<Color>,
    label: Option<Color>,
    class: fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style,
) -> impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<> {
    use iced_widget::button::{Status, Style};

    let opacity = b.disabled_opacity;
    let source = *b;

    move |theme, status| {
        let iced = class(theme, status);
        let own = class(theme, Status::Active);
        let idle = fill.unwrap_or(painted(own.background));
        let idle_label = label.unwrap_or(own.text_color);
        let outline = source.border.or(own.border);
        let (background, text_color, border) = match status {
            Status::Active => (
                Some(Background::Color(idle)),
                idle_label,
                outline.over(idle),
            ),
            // Neither the fill nor the label of these two states has a native
            // source, so each is as [`in_state`] gives it against this
            // class.
            Status::Hovered | Status::Pressed => {
                let background = in_state(
                    None,
                    Some(Background::Color(idle)),
                    (own.background, iced.background),
                );
                // iced's own classes keep the letters it paired with the fill
                // at rest; where the theme states none they are paired with
                // the state's fill, as iced's palette pairs its `strong`.
                let label = match (label, painted(background)) {
                    (None, fill) if fill != idle => {
                        iced_core::theme::palette::Pair::new(fill, theme.palette().text).text
                    }
                    _ => in_state(None, idle_label, (own.text_color, iced.text_color)),
                };
                (
                    background,
                    label,
                    source.border_at(theme, status, painted(background), class),
                )
            }
            Status::Disabled => {
                // The disabled pair is that of the button `source` describes
                // (the push button's where the theme states the class none),
                // so that button's rest tells whether it is one of its own.
                let (plain, plain_label, _) = source.at_rest(theme);
                let (fill, label, idle_label) = match source.disabled_background {
                    Some(_) => (
                        source.disabled_background,
                        source.disabled_label,
                        plain_label,
                    ),
                    None => (None, None, idle_label),
                };
                let (fill, label, border) = disabled_button(
                    (fill, source.other_disabled_gradient),
                    idle,
                    label,
                    idle_label,
                    outline.with(source.disabled_border_color),
                    (opacity, source.window_background),
                    (plain, plain_label, outline),
                );
                (Some(Background::Color(fill)), label, border)
            }
        };
        Style {
            background,
            text_color,
            border,
            shadow: iced.shadow,
            snap: iced.snap,
        }
    }
}

/// [`crate::styles::button_primary`] of what it reads.
pub(crate) fn button_primary_from(
    b: &ButtonSource,
) -> impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<> {
    stated_class_button(&b.primary(), iced_widget::button::primary)
}

/// A stated destructive button, its colours and strokes in `b`'s own
/// fields and its primary ones, in place of iced's `button::danger`.
pub(crate) fn button_destructive_from(
    b: &ButtonSource,
) -> impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<> {
    stated_class_button(b, iced_widget::button::danger)
}

/// [`class_button`] of `b`'s primary fill and label, in place of iced's own
/// `replaced`, with the fills and labels the theme states for it hovered and
/// pressed.
fn stated_class_button(
    b: &ButtonSource,
    replaced: fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style,
) -> impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<> {
    use iced_widget::button::{Status, Style};

    let class = class_button(b, b.primary_background, b.primary_label, replaced);

    // Hovered and pressed, the fill and label the theme states for the
    // button in that state, painted as given; where it states no
    // fill, iced's own: iced_widget 0.14.2 `button.rs` `primary` paints
    // `palette.primary.strong` hovered and the base pressed, and iced_core
    // 0.14.0 `theme/palette.rs` `Primary::generate` derives them from the
    // fill at rest (`strong = deviate(base, 0.1)`), so they are generated
    // from the stated fill at rest; the class's own where none is stated.
    // `danger` and `Danger::generate` do the same.
    let generated = b.primary_background.map(|fill| {
        let primary =
            iced_core::theme::palette::Primary::generate(fill, b.window_background, b.window_text);
        (primary.strong.color, primary.base.color)
    });
    let stated = (
        b.primary_hover_background.map(Layer::as_given),
        b.primary_active_background.map(Layer::as_given),
    );
    let labels = (b.primary_hover_label, b.primary_active_label);
    let label = b.primary_label;
    let source = *b;

    move |theme, status| {
        let style = class(theme, status);
        let (own, own_label, iced) = match status {
            Status::Hovered => (stated.0, labels.0, generated.map(|(hovered, _)| hovered)),
            Status::Pressed => (stated.1, labels.1, generated.map(|(_, pressed)| pressed)),
            Status::Active | Status::Disabled => return style,
        };
        let text_color = own_label.or(label).unwrap_or(style.text_color);
        let Some(background) = own.or(iced) else {
            return Style {
                text_color,
                ..style
            };
        };
        Style {
            background: Some(Background::Color(background)),
            text_color,
            border: source.border_at(theme, status, background, replaced),
            ..style
        }
    }
}

/// [`crate::styles::button_default`] of what it reads, `off` with the
/// disabled default button's fill and border in place of the plain one's.
pub(crate) fn button_default_from(
    b: &ButtonSource,
    off: &ButtonSource,
) -> impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<> {
    use iced_widget::button::{Status, Style};

    let plain = button_from(b);
    let off = button_from(off);
    let primary = button_primary_from(b);

    let fill = b.default_background;
    let source = *b;

    move |theme, status| {
        let Some(fill) = fill else {
            return primary(theme, status);
        };
        let (_, rest_label, outline) = source.at_rest(theme);
        let label = source.default_label.unwrap_or(rest_label);
        let border = outline.with(source.default_border_color);
        let hovered_border = border.with(source.hover_border_color);
        let pressed_border = border.with(source.pressed_border_color);
        let rest = plain(theme, Status::Active);
        match status {
            Status::Active => Style {
                background: Some(Background::Color(fill)),
                text_color: label,
                border: border.over(fill),
                ..rest
            },
            Status::Hovered => Style {
                background: Some(Background::Color(fill)),
                text_color: label,
                border: hovered_border.over(fill),
                ..rest
            },
            Status::Pressed => {
                let style = plain(theme, Status::Pressed);
                Style {
                    border: pressed_border.over(painted(style.background)),
                    ..style
                }
            }
            Status::Disabled => off(theme, Status::Disabled),
        }
    }
}

/// What [`crate::styles::button_link`] reads. A hover or pressed fill
/// `None` is iced's own text button's for the status (spec §2,
/// `from_state`), a hover or pressed label `None` the one at rest
/// ([`flat_label`]). The fill and the label at rest and the disabled label the
/// theme leaves unstated are `None`, iced's own text button's (spec §10,
/// rule 0).
#[derive(Clone, Copy, Debug)]
pub(crate) struct LinkSource {
    pub background: Option<Color>,
    /// The hover layer over the idle fill.
    pub hover_background: Option<Layer>,
    /// The pressed layer over the idle fill.
    pub pressed_background: Option<Layer>,
    pub label: Option<Color>,
    pub hover_label: Option<Color>,
    pub active_label: Option<Color>,
    pub disabled_label: Option<Color>,
    pub disabled_opacity: f32,
    /// The corners of the box a fill is drawn in; `None`, iced's own text
    /// button's, where the theme states none.
    pub radius: Option<f32>,
}

/// [`crate::styles::button_link`] of what it reads.
pub(crate) fn button_link_from(
    l: &LinkSource,
) -> impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<> {
    use iced_widget::button::{Status, Style};

    let source = *l;
    let hovered_label = l.hover_label;
    let pressed_label = l.active_label;
    // Dimmed once: a disabled label other than at rest is drawn as stated.
    let disabled_label = l.disabled_label.map(|label| {
        if l.label == Some(label) {
            faded(label, l.disabled_opacity)
        } else {
            label
        }
    });

    move |theme, status| {
        let iced = iced_widget::button::text(theme, status);
        // A fill the theme states nothing for in a hover or a press is as
        // [`in_state`] gives it against iced's own text button, a label the
        // one at rest ([`flat_label`]); each at rest and the disabled label
        // are iced's own where the theme leaves them unstated.
        let rest = iced_widget::button::text(theme, Status::Active);
        let idle = source.background.map(Background::Color).or(rest.background);
        let label = source.label.unwrap_or(rest.text_color);
        let layered =
            |layer: Option<Layer>| layer.map(|layer| Background::Color(layer.over(painted(idle))));
        let (hovered, pressed) = (
            layered(source.hover_background),
            layered(source.pressed_background),
        );
        let own = |fill: Option<Background>, text: Option<Color>| {
            (
                in_state(fill.map(Some), idle, (rest.background, iced.background)),
                flat_label(text, Some(label), theme, status),
            )
        };
        let (background, text_color) = match status {
            Status::Active => (idle, label),
            Status::Hovered => own(hovered, hovered_label),
            Status::Pressed => own(pressed, pressed_label),
            Status::Disabled => (idle, disabled_label.unwrap_or(iced.text_color)),
        };
        Style {
            background,
            text_color,
            border: Border {
                radius: source.radius.map_or(iced.border.radius, Radius::new),
                ..iced.border
            },
            shadow: iced.shadow,
            snap: iced.snap,
        }
    }
}

/// The values [`crate::styles::text_input`] and
/// [`crate::styles::text_editor`] each emit, of the field's
/// [`InputSource`]: the fill, the border and the value of a field at rest
/// and disabled, the hovered and focused fields' strokes, and the two
/// colours every state shares. The model gives the editor every colour of
/// its own, from `text_area`.
#[derive(Clone, Copy)]
struct InputColors {
    active: (Color, Border, Color),
    border: Outline,
    hover_fill: Option<Color>,
    focus_fill: Option<Color>,
    hover_line: Option<Line>,
    focus_line: Option<Line>,
    disabled: (Color, Border, Color),
    /// `None` where the theme leaves it unstated, iced's own in the status.
    placeholder: Option<Color>,
    disabled_placeholder: DisabledHint,
    selection: Color,
}

impl InputColors {
    /// The field's values, each the theme leaves unstated iced's own field's
    /// (spec §10, rule 0): `own` its fill, border and value at rest,
    /// `own_disabled_value` its disabled value.
    fn new(i: &InputSource, own: (Color, Border, Color), own_disabled_value: Color) -> Self {
        let (own_fill, own_border, own_value) = own;
        let idle = i.background.unwrap_or(own_fill);
        // A translucent disabled fill replaces the idle one and lets the
        // window through, so it is emitted as given.
        let disabled = i.disabled_background.unwrap_or(idle);
        let text = i.text.unwrap_or(own_value);
        let opacity = i.disabled_opacity;

        let border = i.border.or(own_border);
        // A field the theme states no opacity for is faded as iced's own
        // disabled field is: not at all (iced_widget 0.14.2
        // `src/text_input.rs`, `default`, `Status::Disabled`).
        let fade = |color: Color| opacity.map_or(color, |opacity| faded(color, opacity));
        // Dimmed once: a disabled fill, stroke or value other than at rest
        // is drawn as stated.
        let dim = |color: Color, rest: Color| if color == rest { fade(color) } else { color };
        let own_disabled =
            (i.disabled_background).is_some_and(|fill| fill != idle || i.other_disabled_gradient);
        let disabled_line = border.with(i.disabled_border_color);
        let disabled_border = match opacity {
            Some(opacity) => {
                disabled_border((disabled_line, border), (disabled, own_disabled), opacity)
            }
            None => disabled_line.over(disabled),
        };

        Self {
            active: (idle, border.over(idle), text),
            border,
            hover_fill: i.hover_background,
            focus_fill: i.focus_background,
            hover_line: i.hover_border_color,
            focus_line: i.focus_border_color,
            disabled: (
                if own_disabled {
                    disabled
                } else {
                    fade(disabled)
                },
                disabled_border,
                in_state(
                    i.disabled_text.map(|value| dim(value, text)),
                    fade(text),
                    (own_value, own_disabled_value),
                ),
            ),
            placeholder: i.placeholder,
            disabled_placeholder: i.disabled_placeholder,
            selection: i.selection,
        }
    }

    /// The placeholder of a field that is `disabled` or not, `own` iced's
    /// own in the status, where the theme leaves it unstated.
    fn placeholder(&self, own: Color, disabled: bool) -> Color {
        let rest = self.placeholder.unwrap_or(own);
        if disabled {
            self.disabled_placeholder.over(rest)
        } else {
            rest
        }
    }

    /// The hovered field: its fill where the theme states one for the
    /// state, else at rest, its value at rest, and its stroke where the
    /// theme states one for the state, else the border as
    /// [`Outline::in_state`] gives it against `iced`, iced's own field's
    /// border at rest and hovered.
    fn hovered(&self, iced: (Border, Border)) -> (Color, Border, Color) {
        self.in_state(self.hover_fill, self.hover_line, iced)
    }

    /// The focused field, as the hovered one, against iced's own field's
    /// border at rest and focused. The field draws no focus ring:
    /// [`crate::focus_ring()`] paints every ring over the field, an inset
    /// one as the band over its outermost width (spec §2, `FocusIndicator`).
    fn focused(&self, iced: (Border, Border)) -> (Color, Border, Color) {
        self.in_state(self.focus_fill, self.focus_line, iced)
    }

    fn in_state(
        &self,
        fill: Option<Color>,
        line: Option<Line>,
        iced: (Border, Border),
    ) -> (Color, Border, Color) {
        let (idle, _, text) = self.active;
        let fill = fill.unwrap_or(idle);
        (fill, self.border.in_state(line, fill, iced), text)
    }
}

/// What the field styles read: the field's colours and its border.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct InputSource {
    /// The fill, the value, the placeholder and the border at rest: each
    /// `None` (a border property) where the theme leaves it unstated,
    /// iced's own field's (spec §10, rule 0).
    /// The disabled value where the theme states it for the disabled state
    /// (a rule for `DISABLED`, spec §2, `from_state`);
    /// `None` where it does not, iced's own disabled value where iced's own
    /// field changes it, else the value at rest ([`in_state`]).
    pub background: Option<Color>,
    /// The hovered and the focused fill where a rule states one for the
    /// state, else the fill at rest.
    pub hover_background: Option<Color>,
    pub focus_background: Option<Color>,
    pub disabled_background: Option<Color>,
    /// [`ButtonSource::other_disabled_gradient`], a field's.
    pub other_disabled_gradient: bool,
    pub text: Option<Color>,
    pub disabled_text: Option<Color>,
    pub disabled_opacity: Option<f32>,
    pub border: PartOutline,
    pub hover_border_color: Option<Line>,
    pub focus_border_color: Option<Line>,
    /// The disabled field's stroke where a rule for `DISABLED` states one,
    /// else the stroke at rest.
    pub disabled_border_color: Option<Line>,
    pub placeholder: Option<Color>,
    pub disabled_placeholder: DisabledHint,
    pub selection: Color,
}

/// [`crate::styles::text_input`] of what it reads.
pub(crate) fn text_input_from(
    s: &InputSource,
) -> impl Fn(&Theme, iced_widget::text_input::Status) -> iced_widget::text_input::Style + Clone + use<>
{
    use iced_widget::text_input::{Status, Style, default};

    let s = *s;

    move |theme, status| {
        let iced = default(theme, status);
        let rest = default(theme, Status::Active);
        let input = InputColors::new(
            &s,
            (painted(Some(rest.background)), rest.border, rest.value),
            default(theme, Status::Disabled).value,
        );
        let own = || {
            (
                iced_widget::text_input::default(theme, Status::Active).border,
                iced.border,
            )
        };
        let (background, border, value) = match status {
            Status::Active => input.active,
            Status::Hovered => input.hovered(own()),
            // A field that is focused *and* hovered takes the focus border,
            // as iced's own default does: its `Focused` arm ignores
            // `is_hovered` (`text_input.rs:1783-1789`).
            Status::Focused { is_hovered: _ } => input.focused(own()),
            Status::Disabled => input.disabled,
        };
        Style {
            background: Background::Color(background),
            border,
            icon: iced.icon,
            placeholder: input.placeholder(iced.placeholder, matches!(status, Status::Disabled)),
            value,
            selection: input.selection,
        }
    }
}

/// [`crate::styles::text_editor`] of what it reads.
pub(crate) fn text_editor_from(
    s: &InputSource,
) -> impl Fn(&Theme, iced_widget::text_editor::Status) -> iced_widget::text_editor::Style + Clone + use<>
{
    use iced_widget::text_editor::{Status, Style, default};

    let s = *s;

    move |theme, status| {
        let iced = default(theme, status);
        let rest = default(theme, Status::Active);
        let input = InputColors::new(
            &s,
            (painted(Some(rest.background)), rest.border, rest.value),
            default(theme, Status::Disabled).value,
        );
        let own = || (rest.border, iced.border);
        let (background, border, value) = match status {
            Status::Active => input.active,
            Status::Hovered => input.hovered(own()),
            // Focused and hovered takes the focus border here too, as iced's
            // own default does (`text_editor.rs:1490`).
            Status::Focused { is_hovered: _ } => input.focused(own()),
            Status::Disabled => input.disabled,
        };
        Style {
            background: Background::Color(background),
            border,
            placeholder: input.placeholder(iced.placeholder, matches!(status, Status::Disabled)),
            value,
            selection: input.selection,
        }
    }
}

/// The fills, the border strokes and the label a box, or a radio, that is
/// not disabled shows. The four hover values are `None` where the theme
/// states nothing for the hovered box, which is then iced's own (spec §2,
/// `from_state`). A fill or a stroke at rest the theme leaves unstated is
/// `None`, iced's own control's at rest (spec §10, rule 0).
#[derive(Clone, Copy, Debug)]
pub(crate) struct CheckFills {
    pub checked: Option<Color>,
    /// The unchecked fill: the indicator's at rest.
    pub unchecked: Option<Color>,
    /// The fill of an unchecked box under the pointer: its hover layer over
    /// the unchecked fill.
    pub hover_fill: Option<Color>,
    /// The fill of a checked box under the pointer.
    pub checked_hover_fill: Option<Color>,
    pub checked_border: Option<Line>,
    /// The unchecked border: the indicator's stroke at rest.
    pub unchecked_border: Option<Line>,
    /// The border of an unchecked box under the pointer.
    pub hover_border: Option<Line>,
    /// The border of a checked box under the pointer.
    pub checked_hover_border: Option<Line>,
    /// The label of a box under the pointer.
    pub hover_label: Option<Color>,
}

impl CheckFills {
    /// The fill, the border colour and the stroke's width (of the box's
    /// `width`) of a box that is checked or not, under the pointer or not,
    /// the stroke laid over that fill ([`Line::over`]). Under the pointer
    /// each the theme states nothing for is as [`in_state`] gives it against
    /// `iced`, iced's own fill and border at rest and in the status. A fill,
    /// a stroke or a width at rest the theme leaves unstated is iced's own
    /// at rest.
    fn at(
        &self,
        is_checked: bool,
        is_hovered: bool,
        width: Option<f32>,
        iced: impl Fn() -> ((Color, Border), (Color, Border)),
    ) -> (Color, Color, f32) {
        let ((iced_fill, iced_rest), (iced_hover_fill, iced_hover)) = iced();
        let (fill, line) = self.rest(is_checked, (iced_fill, iced_rest));
        let width = width.unwrap_or(iced_rest.width);
        let (hover_fill, hover_line) = if is_checked {
            (self.checked_hover_fill, self.checked_hover_border)
        } else {
            (self.hover_fill, self.hover_border)
        };
        if !is_hovered {
            return (fill, line.over(fill), line.width(width));
        }
        let fill = in_state(hover_fill, fill, (iced_fill, iced_hover_fill));
        let rest = Outline {
            line,
            width,
            radius: iced_rest.radius,
        };
        let border = rest.in_state(hover_line, fill, (iced_rest, iced_hover));
        (fill, border.color, border.width)
    }

    /// The fill and the stroke of a box at rest, checked or not, each the
    /// theme leaves unstated `iced`'s, iced's own fill and border at rest.
    fn rest(&self, is_checked: bool, iced: (Color, Border)) -> (Color, Line) {
        let (fill, line) = if is_checked {
            (self.checked, self.checked_border)
        } else {
            (self.unchecked, self.unchecked_border)
        };
        (
            fill.unwrap_or(iced.0),
            line.unwrap_or(Line::outside(iced.1.color)),
        )
    }
}

/// What the check box style reads from the theme.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CheckboxSource {
    pub fills: CheckFills,
    /// The disabled fill of an unchecked box and of a checked one, soft
    /// options.
    pub disabled_background: Option<Color>,
    pub checked_disabled_background: Option<Color>,
    /// The stroke of a disabled box unchecked and checked, where the theme
    /// states one for the state; `None` where it states none, the stroke
    /// then as [`Outline::in_state`] gives it against iced's own box at
    /// rest and disabled.
    pub disabled_border: Option<Line>,
    pub checked_disabled_border: Option<Line>,
    pub disabled_opacity: Option<f32>,
    /// The check mark.
    pub mark: Option<Color>,
    /// The checked disabled box's mark, where the theme states a disabled
    /// mark.
    pub disabled_mark: Option<Color>,
    /// The labels, the mark, the stroke's width and the corners: each
    /// `None` where the theme leaves it unstated, iced's own box's in the
    /// status (spec §10, rule 0).
    pub label: Option<Color>,
    pub disabled_label: Option<Color>,
    /// The checked disabled box's label: the one a rule for `DISABLED`
    /// states at `DISABLED|CHECKED` by spec §2's two queries, else the
    /// unchecked disabled box's.
    pub checked_disabled_label: Option<Color>,
    pub border_width: Option<f32>,
    pub border_radius: Option<f32>,
}

/// [`crate::styles::checkbox_over`] of what it reads.
pub(crate) fn checkbox_from(
    c: &CheckboxSource,
    backdrop: Color,
) -> impl Fn(&Theme, iced_widget::checkbox::Status) -> iced_widget::checkbox::Style + Clone + use<>
{
    use iced_widget::checkbox::{Status, Style};

    let ground = backdrop;

    let fills = c.fills;
    // A translucent disabled fill replaces the idle one, so it is as given. With
    // none stated the platform dims by opacity alone
    // (`docs/platform-facts.md` §2.1.6): the box keeps its enabled look.
    let disabled = c.disabled_background;
    let checked_disabled = c.checked_disabled_background;
    let (disabled_border, checked_disabled_border) = (c.disabled_border, c.checked_disabled_border);
    let opacity = c.disabled_opacity;

    let mark = c.mark;
    let disabled_mark = c.disabled_mark;
    let label = c.label;
    let disabled_label = c.disabled_label;
    let checked_disabled_label = c.checked_disabled_label;

    let border_width = c.border_width;
    let border_radius = c.border_radius.map(Radius::new);

    move |theme, status| {
        let own = |status| {
            let own = iced_widget::checkbox::primary(theme, status);
            (painted(Some(own.background)), own.border, own.text_color)
        };
        let own_style = iced_widget::checkbox::primary(theme, status);
        let mark = mark.unwrap_or(own_style.icon_color);
        let (background, border_color, text_color, icon_color, width) = match status {
            Status::Active { is_checked } => {
                let (fill, border, width) = fills.at(is_checked, false, border_width, || {
                    let (fill, border, _) = own(status);
                    ((fill, border), (fill, border))
                });
                (fill, border, label.or(own_style.text_color), mark, width)
            }
            Status::Hovered { is_checked } => {
                let rest = own(Status::Active { is_checked });
                let hovered = own(status);
                let (fill, border, width) = fills.at(is_checked, true, border_width, || {
                    ((rest.0, rest.1), (hovered.0, hovered.1))
                });
                let text = in_state(
                    fills.hover_label.map(Some),
                    label.or(rest.2),
                    (rest.2, hovered.2),
                );
                (fill, border, text, mark, width)
            }
            // The platform states one disabled fill for both, and the box
            // keeps the outline that says whether it is checked. The mark
            // leaves the accent with the fill: `indicator_color` is the
            // on-accent color, and a disabled box no longer shows the accent,
            // so the mark takes the one foreground the platform states for
            // everything it dims -- the same field the disabled label takes.
            // With no disabled fill stated the box is its enabled self. A
            // disabled mark the theme states is drawn in its own colour. A
            // disabled stroke the theme states is drawn; one it leaves
            // unstated is as `Outline::in_state` gives it against iced's own
            // box, which recolours its border when disabled (iced_widget
            // 0.14.2 `src/checkbox.rs`, `primary`: `background.weak` for
            // `background.strong` unchecked, `background.strong` for
            // `primary.base` checked). The box is then faded by
            // `checkbox.disabled_opacity` as one widget over the ground: the
            // border and the mark on the fill; but a box, a mark and a label
            // the theme states in another colour than the enabled one's are
            // drawn as stated, and what lies on such a box is faded over it.
            Status::Disabled { is_checked } => {
                let (stated_line, disabled, text) = if is_checked {
                    (
                        checked_disabled_border,
                        checked_disabled,
                        checked_disabled_label,
                    )
                } else {
                    (disabled_border, disabled, disabled_label)
                };
                let (own_fill, own_rest, _) = own(Status::Active { is_checked });
                let (_, own_disabled, _) = own(status);
                let (at_rest, line) = fills.rest(is_checked, (own_fill, own_rest));
                let text = text.map(|off| (off, label.unwrap_or(off)));
                // Each colour with the enabled one's: the mark that takes the
                // disabled label's is stated where that is.
                let (background, lettered) = match disabled {
                    Some(fill) => (fill, text.unwrap_or((own_style.icon_color, mark))),
                    None => (at_rest, (mark, mark)),
                };
                let mark = (disabled_mark.filter(|_| is_checked)).map_or(lettered, |m| (m, mark));
                let fill = composite_over(background, ground);
                let rest = Outline {
                    line,
                    width: border_width.unwrap_or(own_rest.width),
                    radius: own_rest.radius,
                };
                let border = rest.in_state(stated_line, background, (own_rest, own_disabled));
                let own_box = background != at_rest
                    || (stated_line.is_some() && border.color != rest.over(at_rest).color);
                let on_box = if own_box { fill } else { ground };
                let fade_box = |under: Color, color: Color| match opacity {
                    Some(opacity) if !own_box => faded_as_one(ground, under, color, opacity),
                    _ => color,
                };
                (
                    fade_box(ground, background),
                    fade_box(fill, border.color),
                    text.map(|text| dimmed_as_one((ground, ground), text, opacity))
                        .or(own_style.text_color),
                    dimmed_as_one((on_box, fill), mark, opacity),
                    border.width,
                )
            }
        };
        Style {
            background: Background::Color(background),
            icon_color,
            border: Border {
                color: border_color,
                width,
                radius: border_radius.unwrap_or(own_style.border.radius),
            },
            text_color,
        }
    }
}

/// [`crate::styles::radio`] of what it reads: the circle's fills and borders, the dot, the
/// label and the border's width, each the theme leaves unstated (`None`)
/// iced's own radio's in the status (spec §10, rule 0).
pub(crate) fn radio_from(
    fills: CheckFills,
    dot: Option<Color>,
    label: Option<Color>,
    border_width: Option<f32>,
) -> impl Fn(&Theme, iced_widget::radio::Status) -> iced_widget::radio::Style + Clone + use<> {
    use iced_widget::radio::{Status, Style};

    move |theme, status| {
        let own = |status| {
            let own = iced_widget::radio::default(theme, status);
            let border = Border {
                color: own.border_color,
                width: own.border_width,
                radius: Radius::default(),
            };
            (painted(Some(own.background)), border, own.text_color)
        };
        let (background, border_color, text_color, border_width) = match status {
            Status::Active { is_selected } => {
                let (fill, border, width) = fills.at(is_selected, false, border_width, || {
                    let (fill, border, _) = own(status);
                    ((fill, border), (fill, border))
                });
                (fill, border, label.or(own(status).2), width)
            }
            Status::Hovered { is_selected } => {
                let rest = own(Status::Active { is_selected });
                let hovered = own(status);
                let (fill, border, width) = fills.at(is_selected, true, border_width, || {
                    ((rest.0, rest.1), (hovered.0, hovered.1))
                });
                let text = in_state(
                    fills.hover_label.map(Some),
                    label.or(rest.2),
                    (rest.2, hovered.2),
                );
                (fill, border, text, width)
            }
        };
        Style {
            background: Background::Color(background),
            dot_color: dot.unwrap_or(iced_widget::radio::default(theme, status).dot_color),
            border_width,
            border_color,
            text_color,
        }
    }
}

/// The outlines of a switch's part, off and on in each status, as stated
/// (width, stroke), where the theme states both.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SwitchEdges {
    pub rest: [Option<(f32, Line)>; 2],
    pub hovered: [Option<(f32, Line)>; 2],
    pub disabled: [Option<(f32, Line)>; 2],
}

impl SwitchEdges {
    /// The outline in `status`.
    fn at(&self, status: iced_widget::toggler::Status) -> Option<(f32, Line)> {
        use iced_widget::toggler::Status;
        let ([off, on], is_toggled) = match status {
            Status::Active { is_toggled } => (self.rest, is_toggled),
            Status::Hovered { is_toggled } => (self.hovered, is_toggled),
            Status::Disabled { is_toggled } => (self.disabled, is_toggled),
        };
        if is_toggled { on } else { off }
    }
}

/// What the switch style reads from the theme, `None` where unstated.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SwitchSource {
    /// `None` where the theme states no disabled opacity: a disabled switch
    /// is then drawn in the colours it states, not faded.
    pub disabled_opacity: Option<f32>,
    /// The track and the thumb at rest, on and off: each `None` where the
    /// theme leaves it unstated, iced's own switch's at rest (spec §10, rule
    /// 0).
    pub checked_background: Option<Color>,
    pub unchecked_background: Option<Color>,
    /// The track of a switch under the pointer, on and off: its hover layer
    /// over the track at rest. `None` where the theme states nothing for the
    /// hovered switch, which is then iced's own (spec §2, `from_state`).
    pub hovered_checked_background: Option<Color>,
    pub hovered_unchecked_background: Option<Color>,
    pub disabled_checked_background: Option<Color>,
    pub disabled_unchecked_background: Option<Color>,
    pub thumb_background: Option<Color>,
    /// The off thumb: `switch.thumb(NONE)`'s fill.
    pub unchecked_thumb_background: Option<Color>,
    /// The thumb of a hovered switch, on and off.
    pub hovered_thumb: Option<Color>,
    pub hovered_unchecked_thumb: Option<Color>,
    /// The thumb of a disabled switch, on and off.
    pub disabled_thumb_color: Option<Color>,
    pub disabled_unchecked_thumb_color: Option<Color>,
    pub track_borders: SwitchEdges,
    pub thumb_borders: SwitchEdges,
    pub track_radius: Option<f32>,
    pub track_height: Option<f32>,
    pub thumb_diameter: Option<f32>,
    /// The off thumb's diameter: `switch.thumb(NONE).min_size[0]`, or the
    /// on one's where that is unset.
    pub unchecked_thumb_diameter: Option<f32>,
}

/// [`crate::styles::toggler_over`] of what it reads.
pub(crate) fn toggler_from(
    s: &SwitchSource,
    backdrop: Color,
) -> impl Fn(&Theme, iced_widget::toggler::Status) -> iced_widget::toggler::Style + Clone + use<> {
    use iced_widget::toggler::{Status, Style};

    let ground = backdrop;
    let opacity = s.disabled_opacity;

    let checked = s.checked_background;
    let unchecked = s.unchecked_background;
    let hovered_checked = s.hovered_checked_background;
    let hovered_unchecked = s.hovered_unchecked_background;
    let hovered_on_thumb = s.hovered_thumb;
    let hovered_off_thumb = s.hovered_unchecked_thumb;
    let disabled_checked = s.disabled_checked_background;
    let disabled_unchecked = s.disabled_unchecked_background;

    let thumb = s.thumb_background;
    // The off thumb: a soft option copying the on one.
    let unchecked_thumb = s.unchecked_thumb_background;
    let disabled_thumb = s.disabled_thumb_color;
    let disabled_unchecked_thumb = s.disabled_unchecked_thumb_color;

    // The outlines, where the theme states a colour and a width: the track's
    // per state over that state's fill, a disabled one faded as one with it
    // over the ground, and the thumb's over the thumb (docs/platform-facts.md
    // §2.21). iced's quad paints its border in place of the fill under it,
    // so each stroke is handed to iced as it lies over the fill painted
    // under it ([`Line::over`]).
    // A stroke stated as none is 0 wide, its colour, which no width shows,
    // iced's own (`None` here).
    let over = |edge: Option<(f32, Line)>, fill: Color| {
        edge.map(|(width, line)| (line.width(width), line.drawn.then(|| line.over(fill))))
    };
    let (track_edges, thumb_edges) = (s.track_borders, s.thumb_borders);
    // A disabled switch is faded by `switch.disabled_opacity` as one widget
    // over the ground: the thumb on its track (see `faded_as_one`). A track
    // or a thumb, its fill with its outline, which the theme states in
    // another colour than the enabled one's is drawn as stated, and a switch
    // the theme states no opacity for whole. A part on `under` is faded over
    // `around`; with it, whether it is drawn as stated.
    type Painted = (Color, Option<(f32, Line)>);
    let disabled_part =
        move |(around, under): (Color, Color), (fill, edge): Painted, rest: Painted| {
            let ink = |edge: Option<(f32, Option<Color>)>| edge.and_then(|(_, color)| color);
            let edge = over(edge, fill);
            let stated = fill != rest.0 || ink(edge) != ink(over(rest.1, rest.0));
            let fade = |color: Color| match opacity {
                Some(opacity) if !stated => faded_as_one(around, under, color, opacity),
                _ => color,
            };
            let edge = edge.map(|(width, color)| (width, color.map(fade)));
            (fade(fill), edge, stated)
        };

    let track_radius = s.track_radius.map(Radius::new);
    // Guarded so that a track with no height, or a thumb taller than its
    // track, falls back to iced's own ratio rather than dividing by zero or
    // insetting the thumb by a negative length; so does a theme that states
    // neither. The off thumb is `unchecked_thumb_diameter` across where the
    // theme states one.
    let track_height = s.track_height;
    let ratio = |thumb: Option<f32>| {
        let (height, thumb) = track_height.zip(thumb)?;
        if height > 0.0 && thumb >= 0.0 && thumb <= height {
            Some((height - thumb) / (2.0 * height))
        } else {
            None
        }
    };
    let padding_ratio = ratio(s.thumb_diameter);
    let unchecked_padding_ratio = ratio(s.unchecked_thumb_diameter);

    move |theme, status| {
        let iced = iced_widget::toggler::default(theme, status);
        let is_toggled = match status {
            Status::Active { is_toggled }
            | Status::Hovered { is_toggled }
            | Status::Disabled { is_toggled } => is_toggled,
        };
        // The track and the thumb at rest, each the theme leaves unstated
        // iced's own at rest (spec §10, rule 0).
        let own = iced_widget::toggler::default(theme, Status::Active { is_toggled });
        let (own_track, own_thumb) = (painted(Some(own.background)), painted(Some(own.foreground)));
        let (track, knob) = if is_toggled {
            (checked, thumb)
        } else {
            (unchecked, unchecked_thumb)
        };
        let (track_edge, thumb_edge) = (track_edges.at(status), thumb_edges.at(status));
        let (track, knob) = (track.unwrap_or(own_track), knob.unwrap_or(own_thumb));
        let (background, foreground, track_edge, thumb_edge) = match status {
            Status::Active { .. } => (track, knob, over(track_edge, track), over(thumb_edge, knob)),
            // The track and the thumb the theme states nothing for under the
            // pointer are as [`in_state`] gives them against iced's own.
            Status::Hovered { .. } => {
                let (hovered, hovered_thumb) = if is_toggled {
                    (hovered_checked, hovered_on_thumb)
                } else {
                    (hovered_unchecked, hovered_off_thumb)
                };
                let background =
                    in_state(hovered, track, (own_track, painted(Some(iced.background))));
                let foreground = in_state(
                    hovered_thumb,
                    knob,
                    (own_thumb, painted(Some(iced.foreground))),
                );
                (
                    background,
                    foreground,
                    over(track_edge, background),
                    over(thumb_edge, foreground),
                )
            }
            Status::Disabled { .. } => {
                let (fill, thumb_fill) = if is_toggled {
                    (disabled_checked, disabled_thumb)
                } else {
                    (disabled_unchecked, disabled_unchecked_thumb)
                };
                let (fill, thumb_fill) = (fill.unwrap_or(track), thumb_fill.unwrap_or(knob));
                let rest = Status::Active { is_toggled };
                let (background, track_edge, track_stated) = disabled_part(
                    (ground, ground),
                    (fill, track_edge),
                    (track, track_edges.at(rest)),
                );
                let under = composite_over(fill, ground);
                let around = if track_stated { under } else { ground };
                let (foreground, thumb_edge, _) = disabled_part(
                    (around, under),
                    (thumb_fill, thumb_edge),
                    (knob, thumb_edges.at(rest)),
                );
                (background, foreground, track_edge, thumb_edge)
            }
        };
        let padding_ratio = if is_toggled {
            padding_ratio
        } else {
            unchecked_padding_ratio
        };
        let (background_border_width, background_border_color) = track_edge.map_or(
            (iced.background_border_width, iced.background_border_color),
            |(width, color)| (width, color.unwrap_or(iced.background_border_color)),
        );
        let (foreground_border_width, foreground_border_color) = thumb_edge.map_or(
            (iced.foreground_border_width, iced.foreground_border_color),
            |(width, color)| (width, color.unwrap_or(iced.foreground_border_color)),
        );
        Style {
            background: Background::Color(background),
            background_border_width,
            background_border_color,
            foreground: Background::Color(foreground),
            foreground_border_width,
            foreground_border_color,
            text_color: iced.text_color,
            border_radius: track_radius.or(iced.border_radius),
            padding_ratio: padding_ratio.unwrap_or(iced.padding_ratio),
        }
    }
}

/// What the drop-down field's style reads from the theme, `None` where
/// unstated.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PickListSource {
    /// The fill, the label, the placeholder and the border at rest: each
    /// `None` (a border property) where the theme leaves it unstated, iced's
    /// own field's (spec §10, rule 0).
    pub background: Option<Color>,
    /// The field under the pointer: its hover layer over the idle fill.
    /// `None` where the theme states nothing for the hovered field, which is
    /// then iced's own (spec §2, `from_state`).
    pub hovered_background: Option<Color>,
    pub label: Option<Color>,
    pub placeholder: Option<Color>,
    /// The open field's layer over the idle fill; `None` where the theme
    /// states none.
    pub open_background: Option<Layer>,
    /// The open field's layer under the pointer.
    pub open_hover_background: Option<Layer>,
    pub border: PartOutline,
    /// The border under the pointer, `None` as the hover fill.
    pub hover_border_color: Option<Line>,
    /// The open field's border; `None` where the theme states none.
    pub open_border_color: Option<Line>,
    /// The open field's border under the pointer.
    pub open_hover_border_color: Option<Line>,
}

/// [`crate::styles::pick_list`] of what it reads.
pub(crate) fn pick_list_from(
    c: &PickListSource,
) -> impl Fn(&Theme, iced_widget::pick_list::Status) -> iced_widget::pick_list::Style + Clone + use<>
{
    use iced_widget::pick_list::{Status, Style};

    let idle = c.background;
    let hovered = c.hovered_background;

    let label = c.label;
    let placeholder = c.placeholder;

    let open = c.open_background;
    let open_hovered = c.open_hover_background;

    let border = c.border;
    let hovered_border = c.hover_border_color;
    let open_border = c.open_border_color;
    let open_hovered_border = c.open_hover_border_color;

    move |theme, status| {
        let iced = iced_widget::pick_list::default(theme, status);
        let rest = iced_widget::pick_list::default(theme, Status::Active);
        // The fill, the label, the placeholder and the border at rest, each
        // the theme leaves unstated iced's own at rest (spec §10, rule 0).
        let idle = idle.unwrap_or(painted(Some(rest.background)));
        let label = label.unwrap_or(rest.text_color);
        let placeholder = placeholder.unwrap_or(iced.placeholder_color);
        let border = border.or(rest.border);
        let open = open.map(|fill| fill.over(idle));
        let open_hovered = open_hovered.map(|fill| fill.over(idle));
        // The fill and the stroke the theme states for the status: the
        // pointer's, and an open field's own over them; each it states
        // nothing for is as [`in_state`] gives it against iced's own.
        let (fill, line) = match status {
            Status::Active => (Some(idle), Some(border.line)),
            Status::Hovered => (hovered, hovered_border),
            Status::Opened { is_hovered: false } => (open, open_border),
            Status::Opened { is_hovered: true } => (
                open_hovered.or(hovered),
                open_hovered_border.or(hovered_border),
            ),
        };
        let background = in_state(
            fill,
            idle,
            (
                painted(Some(rest.background)),
                painted(Some(iced.background)),
            ),
        );
        Style {
            text_color: in_state(None, label, (rest.text_color, iced.text_color)),
            placeholder_color: placeholder,
            handle_color: iced.handle_color,
            background: Background::Color(background),
            border: border.in_state(line, background, (rest.border, iced.border)),
        }
    }
}

/// What the menu style reads from the theme. Each value `None` is one the
/// theme leaves unstated, iced's own then (`overlay::menu::default`; spec
/// §10, rule 0, and §2, `from_state`, for the two hovered values).
#[derive(Clone, Copy, Debug)]
pub(crate) struct MenuSource {
    pub background: Option<Color>,
    pub label: Option<Color>,
    /// The label of the item under the pointer.
    pub selected_label: Option<Color>,
    /// The highlight of the item under the pointer, painted as given over
    /// the panel.
    pub selected_background: Option<Color>,
    /// The frame's stroke; `None` with a stated `width` is no line.
    pub line: Option<Line>,
    pub width: Option<f32>,
    /// The one radius iced rounds the popup and the item highlight with.
    pub radius: Option<f32>,
    pub shadow: Option<Shadow>,
}

/// [`crate::styles::menu`] of what it reads. The frame's stroke is laid over the panel's
/// fill ([`Line::over`]); a selected row is a highlight iced paints over the
/// panel, so its fill is as given.
pub(crate) fn menu_from(
    m: &MenuSource,
) -> impl Fn(&Theme) -> iced_widget::overlay::menu::Style + Clone + use<> {
    use iced_widget::overlay::menu::Style;

    let m = *m;

    move |theme| {
        let iced = iced_widget::overlay::menu::default(theme);
        let background = m.background.map_or(iced.background, Background::Color);
        let label = m.label.unwrap_or(iced.text_color);
        let border = Border {
            color: match (m.line, m.width) {
                (Some(line), _) => line.over(painted(Some(background))),
                (None, Some(_)) => Border::default().color,
                (None, None) => iced.border.color,
            },
            width: m.width.unwrap_or(iced.border.width),
            radius: m.radius.map_or(iced.border.radius, Radius::new),
        };
        Style {
            background,
            border,
            text_color: label,
            // The item under the pointer against one at rest, which shows
            // the panel ([`in_state`]).
            selected_text_color: in_state(
                m.selected_label,
                label,
                (iced.text_color, iced.selected_text_color),
            ),
            selected_background: in_state(
                m.selected_background.map(Background::Color),
                background,
                (iced.background, iced.selected_background),
            ),
            shadow: m.shadow.unwrap_or(iced.shadow),
        }
    }
}

/// What the slider style reads from the theme, `None` where unstated.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SliderSource {
    /// The filled rail, the rest of the rail and the thumb at rest: each
    /// `None` where the theme leaves it unstated, iced's own slider's (spec
    /// §10, rule 0).
    pub fill_color: Option<Color>,
    /// The filled rail under the pointer and dragged, where the theme
    /// states it.
    pub hovered_fill_color: Option<Color>,
    pub dragged_fill_color: Option<Color>,
    pub track_color: Option<Color>,
    pub track_height: Option<f32>,
    /// The rail's corners; `None`, iced's own shape ([`rail_radius`]), where
    /// the theme states none.
    pub track_radius: Option<Radius>,
    pub thumb_color: Option<Color>,
    /// The thumb under the pointer, its hover layer over the thumb's fill;
    /// `None` where the theme states nothing for the hovered thumb, which
    /// is then iced's own (spec §2, `from_state`).
    pub hovered_thumb: Option<Color>,
    /// The dragged thumb, its pressed layer over the thumb's fill; `None`,
    /// iced's own, where the theme states none.
    pub pressed_thumb: Option<Color>,
    pub thumb_diameter: Option<f32>,
    /// The width of the thumb's outline in every status, where it is drawn.
    pub thumb_border_line_width: Option<f32>,
    /// The thumb's stroke at rest.
    pub thumb_border_color: Option<Line>,
    /// The thumb's stroke under the pointer and while dragged, where the
    /// theme states one for the state, else as [`in_state`] gives it: the
    /// stroke at rest, iced's own handle not changing its border.
    pub thumb_hover_border_color: Option<Line>,
    pub thumb_pressed_border_color: Option<Line>,
}

/// The corner radius that gives a slider's rail `width` thick the shape of
/// `iced`, iced's own rail: its radius in proportion to the thickness,
/// half-round ends on iced's 4 (iced_widget 0.14.2 `src/slider.rs`,
/// `default`: 2).
pub(crate) fn rail_radius(width: f32, iced: &iced_widget::slider::Rail) -> f32 {
    iced.border.radius.top_left * (width / iced.width)
}

/// [`crate::styles::slider`] of what it reads. A rail height or a thumb diameter the
/// theme leaves unstated is iced's own.
pub(crate) fn slider_from(
    s: &SliderSource,
) -> impl Fn(&Theme, iced_widget::slider::Status) -> iced_widget::slider::Style + Clone + use<> {
    use iced_widget::slider::{Handle, HandleShape, Rail, Status, Style};

    let filled = s.fill_color;
    let hovered_filled = s.hovered_fill_color;
    let dragged_filled = s.dragged_fill_color;
    let remaining = s.track_color;
    let rail_width = s.track_height;
    let rail_corners = s.track_radius;

    let thumb = s.thumb_color;
    let hovered_thumb = s.hovered_thumb;
    let pressed_thumb = s.pressed_thumb;
    // The model states the thumb's diameter; iced states a circular handle by
    // its radius.
    let handle_radius = s.thumb_diameter.map(|d| d / 2.0);
    let width = s
        .thumb_border_line_width
        .filter(|w| w.is_finite() && *w > 0.0);
    let edge = move |line: Option<Line>| width.zip(line);
    let rest_edge = edge(s.thumb_border_color);
    let hovered_edge = edge(s.thumb_hover_border_color);
    let pressed_edge = edge(s.thumb_pressed_border_color);

    move |theme, status| {
        let iced = iced_widget::slider::default(theme, status);
        let rest = iced_widget::slider::default(theme, Status::Active);
        // The thumb's fill and the filled rail's the theme states nothing
        // for in this status are as [`in_state`] gives them against iced's
        // own.
        // A thumb or a rail the theme leaves unstated at rest is iced's own
        // at rest (spec §10, rule 0).
        let thumb = thumb.map_or(rest.handle.background, Background::Color);
        let filled = filled.map_or(rest.rail.backgrounds.0, Background::Color);
        let (stated_thumb, stated_fill) = match status {
            Status::Active => (Some(thumb), Some(filled)),
            Status::Hovered => (
                hovered_thumb.map(Background::Color),
                hovered_filled.map(Background::Color),
            ),
            Status::Dragged => (
                pressed_thumb.map(Background::Color),
                dragged_filled.map(Background::Color),
            ),
        };
        let handle_background = in_state(
            stated_thumb,
            thumb,
            (rest.handle.background, iced.handle.background),
        );
        let filled = in_state(
            stated_fill,
            filled,
            (rest.rail.backgrounds.0, iced.rail.backgrounds.0),
        );
        // The thumb's stroke over the fill it paints in this status: the
        // state's own where the theme states one, else each of the width
        // and the colour as [`in_state`] gives it against iced's own handle,
        // the theme's at rest where iced makes no change.
        let under = painted(Some(handle_background));
        let drawn = |edge: Option<(f32, Line)>| edge.map(|(width, line)| (width, line.over(under)));
        let stated = drawn(match status {
            Status::Active => None,
            Status::Hovered => hovered_edge,
            Status::Dragged => pressed_edge,
        });
        let (rest_width, rest_color) =
            drawn(rest_edge).unwrap_or((rest.handle.border_width, rest.handle.border_color));
        let border_width = in_state(
            stated.map(|(width, _)| width),
            rest_width,
            (rest.handle.border_width, iced.handle.border_width),
        );
        let border_color = in_state(
            stated.map(|(_, color)| color),
            rest_color,
            (rest.handle.border_color, iced.handle.border_color),
        );
        let width = rail_width.unwrap_or(iced.rail.width);
        Style {
            rail: Rail {
                backgrounds: (
                    filled,
                    remaining.map_or(iced.rail.backgrounds.1, Background::Color),
                ),
                width,
                border: Border {
                    radius: rail_corners
                        .unwrap_or_else(|| Radius::new(rail_radius(width, &iced.rail))),
                    ..iced.rail.border
                },
            },
            handle: Handle {
                shape: match handle_radius {
                    Some(radius) => HandleShape::Circle { radius },
                    None => iced.handle.shape,
                },
                background: handle_background,
                border_width,
                border_color,
            },
        }
    }
}

/// What the scrollable's style reads from the theme: the rail's fill, the
/// scroller's at rest, under the pointer and dragged, and whether the bar
/// floats.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ScrollbarSource {
    /// The rail's fill and the scroller's at rest: each `None` where the
    /// theme leaves it unstated, iced's own scrollable's (spec §10, rule 0).
    pub track: Option<Color>,
    pub thumb: Option<Color>,
    /// The scroller under the pointer; `None` where the theme states nothing
    /// for the hovered thumb, iced's own then (spec §2, `from_state`).
    pub hovered_thumb: Option<Color>,
    /// The dragged scroller; `None`, iced's own, where the theme states
    /// nothing for the pressed thumb.
    pub dragged_thumb: Option<Color>,
    pub overlay_mode: bool,
    /// The scroller's stroke at rest and its width, laid over its fill;
    /// `None`, iced's own, where the theme states none.
    pub thumb_edge: Option<(f32, Line)>,
    /// The scroller's corners; `None`, iced's own, where the theme states
    /// none.
    pub thumb_radius: Option<Radius>,
    /// The scroller's stroke under the pointer and dragged, where the theme
    /// states one for the state; else as [`in_state`] gives it.
    pub hovered_thumb_line: Option<Line>,
    pub dragged_thumb_line: Option<Line>,
}

/// [`crate::styles::scrollable`] of what it reads. A hovered or dragged scroller the theme
/// states nothing for is iced's own for the status; a scroller's outline or
/// corners it states nothing for are iced's own.
pub(crate) fn scrollable_from(
    s: &ScrollbarSource,
) -> impl Fn(&Theme, iced_widget::scrollable::Status) -> iced_widget::scrollable::Style + Clone + use<>
{
    use iced_widget::scrollable::{AutoScroll, Rail, Scroller, Status, Style};

    let track = s.track;
    let thumb = s.thumb.map(Background::Color);
    let hovered_thumb = s.hovered_thumb.map(Background::Color);
    let dragged_thumb = s.dragged_thumb.map(Background::Color);
    let thumb_edge = s.thumb_edge;
    let thumb_radius = s.thumb_radius;
    let hovered_line = s.hovered_thumb_line;
    let dragged_line = s.dragged_thumb_line;
    let overlay_mode = s.overlay_mode;
    // A floating bar is hidden at rest: iced 0.14 has no auto-hide and draws
    // a floating bar in every status (iced_widget 0.14.2
    // `src/scrollable.rs:1097-1121`, `:1176-1182`), and reveals
    // nothing on scroll, so the closest it comes to the platforms' overlay
    // scrollbar is a bar shown while the pointer is over the scrollable or
    // drags it, and transparent while it is `Active`.
    let floats = overlay_mode;

    move |theme, status| {
        let iced = iced_widget::scrollable::default(theme, status);
        let shown = !(floats && matches!(status, Status::Active { .. }));
        // A rail the theme leaves unstated is iced's own (spec §10, rule 0).
        let rail = |own: Option<Background>| {
            if shown {
                track.map(Background::Color).or(own)
            } else {
                Some(Background::Color(Color::TRANSPARENT))
            }
        };
        // Which scroller the pointer is on decides that axis alone. The
        // disabled flags are named and ignored: an upstream addition to the
        // status then fails to compile here rather than falling into a `..`.
        // A scroller under the pointer or dragged is the theme's where it
        // states one, else as [`in_state`] gives it against iced's own for
        // the status, which `iced` holds on that axis.
        let rest = iced_widget::scrollable::default(
            theme,
            Status::Active {
                is_horizontal_scrollbar_disabled: false,
                is_vertical_scrollbar_disabled: false,
            },
        );
        // Each scroller as its axis's state draws it: the fill the theme
        // states for the state, else as [`in_state`] gives it, and the
        // stroke over that fill, the state's own where the theme states one,
        // else each of its colour, width and radius as [`Outline::in_state`]
        // gives it, against iced's own scroller on that axis. A hidden bar
        // draws no stroke.
        let scroller = |axis: fn(&Style) -> Scroller,
                        state: Option<(Option<Background>, Option<Line>)>| {
            let (rest, now) = (axis(&rest), axis(&iced));
            // A scroller the theme leaves unstated at rest is iced's own at
            // rest (spec §10, rule 0).
            let thumb = thumb.unwrap_or(rest.background);
            let outline = Outline {
                line: thumb_edge.map_or(Line::outside(rest.border.color), |(_, line)| line),
                width: thumb_edge.map_or(rest.border.width, |(width, _)| width),
                radius: thumb_radius.unwrap_or(rest.border.radius),
            };
            let (fill, line) = match state {
                Some((fill, line)) => (
                    in_state(fill, thumb, (rest.background, now.background)),
                    line,
                ),
                None => (thumb, None),
            };
            let border = outline.in_state(line, painted(Some(fill)), (rest.border, now.border));
            if shown {
                Scroller {
                    background: fill,
                    border,
                }
            } else {
                Scroller {
                    background: Background::Color(Color::TRANSPARENT),
                    border: Border {
                        width: 0.0,
                        ..border
                    },
                }
            }
        };
        let vertical = |s: &Style| s.vertical_rail.scroller;
        let horizontal = |s: &Style| s.horizontal_rail.scroller;
        let hovered = Some((hovered_thumb, hovered_line));
        let dragged = Some((dragged_thumb, dragged_line));
        let (vertical, horizontal) = match status {
            Status::Active {
                is_horizontal_scrollbar_disabled: _,
                is_vertical_scrollbar_disabled: _,
            } => (scroller(vertical, None), scroller(horizontal, None)),
            Status::Hovered {
                is_horizontal_scrollbar_hovered,
                is_vertical_scrollbar_hovered,
                is_horizontal_scrollbar_disabled: _,
                is_vertical_scrollbar_disabled: _,
            } => (
                scroller(vertical, hovered.filter(|_| is_vertical_scrollbar_hovered)),
                scroller(
                    horizontal,
                    hovered.filter(|_| is_horizontal_scrollbar_hovered),
                ),
            ),
            Status::Dragged {
                is_horizontal_scrollbar_dragged,
                is_vertical_scrollbar_dragged,
                is_horizontal_scrollbar_disabled: _,
                is_vertical_scrollbar_disabled: _,
            } => (
                scroller(vertical, dragged.filter(|_| is_vertical_scrollbar_dragged)),
                scroller(
                    horizontal,
                    dragged.filter(|_| is_horizontal_scrollbar_dragged),
                ),
            ),
        };
        Style {
            container: iced_widget::container::Style {
                text_color: iced.container.text_color,
                background: iced.container.background,
                border: iced.container.border,
                shadow: iced.container.shadow,
                snap: iced.container.snap,
            },
            vertical_rail: Rail {
                background: rail(iced.vertical_rail.background),
                border: iced.vertical_rail.border,
                scroller: vertical,
            },
            horizontal_rail: Rail {
                background: rail(iced.horizontal_rail.background),
                border: iced.horizontal_rail.border,
                scroller: horizontal,
            },
            gap: iced.gap,
            auto_scroll: AutoScroll {
                background: iced.auto_scroll.background,
                border: iced.auto_scroll.border,
                shadow: iced.auto_scroll.shadow,
                icon: iced.auto_scroll.icon,
            },
        }
    }
}

/// [`crate::styles::scrollbar`] of what it reads: the groove's and the thumb's widths, iced's
/// own where the theme states none, and whether the bar floats.
pub(crate) fn scrollbar_from(
    groove_width: Option<f32>,
    thumb_width: Option<f32>,
    overlay_mode: bool,
) -> iced_widget::scrollable::Scrollbar {
    let mut bar = iced_widget::scrollable::Scrollbar::new();
    if let Some(width) = groove_width {
        bar = bar.width(width);
    }
    if let Some(width) = thumb_width {
        bar = bar.scroller_width(width);
    }

    if overlay_mode { bar } else { bar.spacing(0.0) }
}

/// [`crate::styles::progress_bar`] of what it reads; the groove's border lies on the track.
/// The track, the bar and each border property the theme leaves unstated
/// (`None`) are iced's own bar's (spec §10, rule 0; iced_widget 0.14.2
/// `src/progress_bar.rs`, `primary`, its default class).
pub(crate) fn progress_bar_from(
    track: Option<Color>,
    filled: Option<Color>,
    border: PartOutline,
) -> impl Fn(&Theme) -> iced_widget::progress_bar::Style + Clone + use<> {
    use iced_widget::progress_bar::Style;

    move |theme| {
        let own = iced_widget::progress_bar::primary(theme);
        let background = track.map_or(own.background, Background::Color);
        Style {
            background,
            bar: filled.map_or(own.bar, Background::Color),
            border: border.or(own.border).over(painted(Some(background))),
        }
    }
}

/// [`crate::styles::rule`] and [`crate::styles::toolbar_rule`] of
/// the line's colour; `None` where the
/// theme leaves it unstated, iced's own rule's (spec §10, rule 0).
pub(crate) fn rule_from(
    line: Option<Color>,
) -> impl Fn(&Theme) -> iced_widget::rule::Style + Clone + use<> {
    use iced_widget::rule::Style;

    move |theme| {
        let iced = iced_widget::rule::default(theme);
        Style {
            color: line.unwrap_or(iced.color),
            radius: iced.radius,
            fill_mode: iced.fill_mode,
            snap: iced.snap,
        }
    }
}

/// [`crate::styles::pane_grid`] of the split's colour `hovered` and `picked`
/// (dragged) and its width; a colour `None` where the
/// theme leaves it unstated, iced's own hovered or picked split's then
/// (spec §10, rule 0).
pub(crate) fn pane_grid_from(
    hovered: Option<Color>,
    picked: Option<Color>,
    width: f32,
) -> impl Fn(&Theme) -> iced_widget::pane_grid::Style + Clone + use<> {
    use iced_widget::pane_grid::{Line, Style};

    move |theme| {
        let iced = iced_widget::pane_grid::default(theme);
        let split = |color: Option<Color>, own: Line| Line {
            color: color.unwrap_or(own.color),
            width,
        };
        Style {
            hovered_region: iced.hovered_region,
            picked_split: split(picked, iced.picked_split),
            hovered_split: split(hovered, iced.hovered_split),
        }
    }
}

/// The surfaces [`crate::styles::tooltip`],
/// [`crate::styles::container_card`], [`crate::styles::dialog`]
/// and [`crate::styles::toolbar`] paint, of what they read: the fill, the label colour, and the border on
/// the fill (on no fill where `panel` is `None`), each `None` that keeps
/// `container::Style::default()`'s.
pub(crate) fn panel_from(
    panel: Option<Color>,
    label: Option<Color>,
    border: Option<Outline>,
) -> impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<> {
    use iced_widget::container::Style;

    let border = border.map(|border| border.over(panel.unwrap_or(Color::TRANSPARENT)));

    move |_theme| {
        let iced = Style::default();
        Style {
            text_color: label.or(iced.text_color),
            background: panel.map(Background::Color).or(iced.background),
            border: border.unwrap_or(iced.border),
            shadow: iced.shadow,
            snap: iced.snap,
        }
    }
}

/// Where a segment sits in its segmented control, which decides the corners
/// [`crate::styles::segment`] rounds where the theme states no
/// `segmented_control.segment(NONE).corners`: a segment rounds the corners it shares with the
/// control's outline and no others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentPosition {
    /// The leftmost of several segments: its left corners are rounded.
    First,
    /// Between two others: no corner is rounded.
    Middle,
    /// The rightmost of several segments: its right corners are rounded.
    Last,
    /// The one segment of its control: all four corners are rounded.
    Only,
}

impl SegmentPosition {
    /// The position of segment `index` among `count` segments, counted from
    /// the left.
    #[must_use]
    pub fn of(index: usize, count: usize) -> Self {
        let last = count.saturating_sub(1);
        match (index == 0, index >= last) {
            (true, true) => Self::Only,
            (true, false) => Self::First,
            (false, true) => Self::Last,
            (false, false) => Self::Middle,
        }
    }
}

/// What the segmented control's styles read from the theme, `None` where
/// unstated.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SegmentedSource {
    /// The window under the control.
    pub window_background: Color,
    /// The group fill and an unselected segment's label: each `None` where
    /// the theme leaves it unstated, iced's own container's and segment's
    /// (spec §10, rule 0).
    pub background: Option<Color>,
    pub label: Option<Color>,
    /// The control's outline, its stroke laid over the group fill; each
    /// property the theme leaves unstated iced's own container's.
    pub border: PartOutline,
    /// The line between two segments, as stated; `None` where the theme
    /// states no line, which is then drawn as none.
    pub separator: Option<Color>,
    /// The selected segment's fill and label: each `None` where the theme
    /// leaves it unstated, iced's own segment's (spec §10, rule 0).
    pub active_background: Option<Color>,
    pub active_text_color: Option<Color>,
    /// The selected segment's fill while held, under the pointer and pressed;
    /// `None`, the one at rest.
    pub active_pressed_background: Option<Color>,
    /// The selected segment's label while held, where the theme states one
    /// for `PRESSED`; `None`, the one at rest.
    pub active_pressed_text_color: Option<Color>,
    /// An unselected segment's fill under the pointer, painted as given over
    /// the group; `None` where the theme states none, no fill then.
    pub hover_background: Option<Color>,
    /// An unselected segment's fill while held, under the pointer and
    /// pressed, painted as given; `None` where the theme states none for
    /// either, as [`in_state`] gives it then.
    pub pressed_background: Option<Color>,
    /// An unselected segment's label while held, where the theme states one
    /// for `PRESSED`; `None`, the one at rest.
    pub pressed_label: Option<Color>,
    /// The opacity a disabled control is faded by as one widget; `None`
    /// where the theme states none, its colours then drawn as stated.
    pub disabled_opacity: Option<f32>,
    /// The labels of a disabled control that opacity does not fade, an
    /// unselected segment's and the selected one's: each the theme states in
    /// another colour than the enabled one's; `None` where it does.
    pub disabled_labels: [Option<Color>; 2],
    /// The control's shadow as iced draws one; `None`, iced's own, where
    /// the theme states none.
    pub shadow: Option<Shadow>,
    /// The track's padding round its segments, top, right, bottom, left:
    /// each side the theme states, iced's own container's none
    /// (`Padding::ZERO`) on a side it leaves unstated.
    pub padding: [f32; 4],
    /// Every segment's corners, where the theme states them; `None`, an end
    /// segment's shared corners concentric with the outline and the others
    /// square.
    pub segment_radius: Option<Radius>,
}

/// [`crate::styles::segmented_control`] of what it reads.
pub(crate) fn segmented_control_from(
    s: &SegmentedSource,
    disabled: bool,
) -> impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<> {
    use iced_widget::container::Style;

    let fade = SegmentedFade::of(s, disabled);

    let group = s.background.map(|fill| fade.over_ground(fill));
    let [own, _] = s.disabled_labels;
    let label = own
        .filter(|_| disabled)
        .or_else(|| s.label.map(|label| fade.over_group(label)));

    // The stroke over the group fill where the theme lays it there
    // ([`Line::over`]), the pair on the window, faded with the control; a
    // stroke the theme leaves unstated is iced's own container's.
    let mut border = s
        .border
        .or(Style::default().border)
        .over(s.background.unwrap_or(Color::TRANSPARENT));
    if s.border.stroke.is_some() {
        border.color = fade.over_ground(border.color);
    }
    // The shadow where the theme states one, faded with the control: a
    // widget's opacity scales its shadow's alpha.
    let shadow = s.shadow.map(|shadow| Shadow {
        color: faded(shadow.color, fade.opacity),
        ..shadow
    });

    move |_theme| {
        let iced = Style::default();
        Style {
            text_color: label.or(iced.text_color),
            background: group.map(Background::Color).or(iced.background),
            border,
            shadow: shadow.unwrap_or(iced.shadow),
            snap: iced.snap,
        }
    }
}

/// How a segmented control fades as one widget, disabled: by
/// `segmented_control.disabled_opacity` over the window, each colour
/// composited over what it lies on first
/// ([`crate::styles::segmented_control`]). Enabled, or
/// where the theme states no opacity, an opacity of 1, which leaves every
/// colour as stated.
#[derive(Clone, Copy)]
pub(crate) struct SegmentedFade {
    /// The window under the control.
    ground: Color,
    /// The group fill over the window, what a segment lies on.
    group: Color,
    /// The opacity the control is faded by.
    opacity: f32,
}

impl SegmentedFade {
    pub(crate) fn of(s: &SegmentedSource, disabled: bool) -> Self {
        let ground = s.window_background;
        Self {
            ground,
            group: s
                .background
                .map_or(ground, |fill| composite_over(fill, ground)),
            opacity: match s.disabled_opacity {
                Some(opacity) if disabled => opacity,
                _ => 1.0,
            },
        }
    }

    /// `color` laid on `under`, faded with the control.
    fn over(self, under: Color, color: Color) -> Color {
        faded_as_one(self.ground, under, color, self.opacity)
    }

    /// `color` laid on the window, faded with the control: the group fill and
    /// the outline.
    pub(crate) fn over_ground(self, color: Color) -> Color {
        self.over(self.ground, color)
    }

    /// `color` laid on the group, faded with the control: a separator, a
    /// segment's fill, an unselected segment's label.
    pub(crate) fn over_group(self, color: Color) -> Color {
        self.over(self.group, color)
    }
}

/// [`crate::styles::segment_separator`] of what it reads.
pub(crate) fn segment_separator_from(
    s: &SegmentedSource,
    disabled: bool,
) -> impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<> {
    use iced_widget::container::Style;

    let fade = SegmentedFade::of(s, disabled);
    let line = s.separator.map(|color| fade.over_group(color));

    move |_theme| Style {
        background: line.map(Background::Color),
        ..Style::default()
    }
}

/// [`crate::styles::segment`] of what it reads.
pub(crate) fn segment_from(
    s: &SegmentedSource,
    selected: bool,
    position: SegmentPosition,
) -> impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<> {
    use iced_widget::button::{Status, Style};

    // A fill or a label the theme leaves unstated is iced's own segment's,
    // `button::Style::default()`'s in every status (spec §10, rule 0).
    let (idle, hovered, pressed, label, pressed_label) = if selected {
        let fill = s.active_background;
        (
            fill,
            fill,
            s.active_pressed_background.map(Some),
            s.active_text_color,
            s.active_pressed_text_color,
        )
    } else {
        (
            None,
            s.hover_background,
            s.pressed_background.map(Some),
            s.label,
            s.pressed_label,
        )
    };
    let fade = SegmentedFade::of(s, true);
    let disabled = idle.map(|fill| fade.over_group(fill));
    let [unselected_off, selected_off] = s.disabled_labels;
    let own = if selected {
        selected_off
    } else {
        unselected_off
    };
    let disabled_label = own.or_else(|| {
        label.map(|label| match idle {
            Some(fill) => fade.over(composite_over(fill, fade.group), label),
            None => fade.over_group(label),
        })
    });

    // Every corner of every segment as the theme states them; else a corner
    // the segment shares with the outline is concentric with it: the
    // outline's radius less its width and the larger of the track's two
    // paddings that meet there, never below zero.
    let outline = s.border.or(iced_widget::container::Style::default().border);
    let [top, right, bottom, left] = s.padding;
    let inner = |a: f32, b: f32| (outline.radius.top_left - outline.width - a.max(b)).max(0.0);
    let square = Radius::new(0.0);
    let (top_left, bottom_left) = (inner(top, left), inner(bottom, left));
    let (top_right, bottom_right) = (inner(top, right), inner(bottom, right));
    let shared = match position {
        SegmentPosition::First => Radius {
            top_left,
            bottom_left,
            ..square
        },
        SegmentPosition::Middle => square,
        SegmentPosition::Last => Radius {
            top_right,
            bottom_right,
            ..square
        },
        SegmentPosition::Only => Radius {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        },
    };
    let radius = s.segment_radius.unwrap_or(shared);

    move |_theme, status| {
        let iced = Style::default();
        let fill = |fill: Option<Color>| fill.map(Background::Color);
        let (background, text_color) = match status {
            Status::Active => (fill(idle), label),
            Status::Hovered => (fill(hovered), label),
            // A pressed fill the theme states nothing for is as
            // [`in_state`] gives it against iced's own for a segment,
            // `button::Style::default()` in every status: the fill at rest;
            // so is a pressed label.
            Status::Pressed => (
                in_state(
                    pressed.map(fill),
                    fill(idle),
                    (iced.background, iced.background),
                ),
                pressed_label.or(label),
            ),
            Status::Disabled => (fill(disabled), disabled_label),
        };
        Style {
            background,
            text_color: text_color.unwrap_or(iced.text_color),
            border: Border {
                radius,
                ..iced.border
            },
            shadow: iced.shadow,
            snap: iced.snap,
        }
    }
}

/// What tells a disabled label from an enabled one where the theme letters
/// both alike ([`crate::mapping::styles::faint_label`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Faint {
    /// The theme's opacity, below 1.
    Opacity(f32),
    /// The theme's colour of disabled text, where its opacity dims nothing.
    Color(Color),
}

impl Faint {
    /// The label's colour, `color` enabled.
    pub(crate) fn ink(self, color: Color) -> Color {
        match self {
            Self::Opacity(opacity) => faded(color, opacity),
            Self::Color(disabled) => disabled,
        }
    }
}

/// A disabled field's placeholder: the colour the theme states for it, and
/// what dims it where that is the one at rest
/// ([`crate::mapping::styles::disabled_hint`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DisabledHint {
    pub stated: Option<Color>,
    pub faint: Option<Faint>,
}

impl DisabledHint {
    /// The colour to draw it in, `rest` the one at rest.
    pub(crate) fn over(self, rest: Color) -> Color {
        let color = self.stated.unwrap_or(rest);
        self.faint.map_or(color, |faint| faint.ink(color))
    }
}

/// What the expander's styles read from the theme.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ExpanderSource {
    /// The header's fill at rest; `None` where the theme states none, no
    /// fill then.
    pub header_background: Option<Color>,
    /// A disabled header's fill, where the theme states one for the state;
    /// `None`, the one at rest, where it does not.
    pub disabled_background: Option<Color>,
    /// The header's fill under the pointer, painted as given; `None` where
    /// the theme states none for the state, as [`in_state`] gives it then.
    pub hover_background: Option<Color>,
    /// The header's fill while pressed, painted as given; `None` where the
    /// theme states none, as [`in_state`] gives it then.
    pub pressed_background: Option<Color>,
    /// The header's label: `None` where the theme leaves it unstated, iced's
    /// own header's (spec §10, rule 0).
    pub label: Option<Color>,
    /// Its label under the pointer and while pressed: the theme's answer for
    /// the state, the one at rest where no rule states another.
    pub hover_label: Option<Color>,
    pub pressed_label: Option<Color>,
    /// A disabled header's label: the theme's for it, else the one at rest
    /// told from it ([`Faint`]); `None` as `label` is.
    pub disabled_label: Option<Color>,
    /// The opacity a disabled header's outline is faded by, and its fill
    /// where that is the one at rest: the expander states none of its own,
    /// so the theme's.
    pub disabled_opacity: f32,
    /// The frame's stroke, width and corners; each property the theme
    /// leaves unstated iced's own container's.
    pub border: PartOutline,
    /// The frame's fill: `None` where the theme leaves it unstated, iced's
    /// own container's, none (spec §10, rule 0).
    pub background: Option<Color>,
    pub frame_enabled: Option<bool>,
    /// The frame's shadow as iced draws one; `None`, iced's own, where the
    /// theme states none.
    pub shadow: Option<Shadow>,
}

/// [`crate::styles::expander`] of what it reads.
pub(crate) fn expander_from(
    x: &ExpanderSource,
) -> impl Fn(&Theme, iced_widget::button::Status) -> iced_widget::button::Style + Clone + use<> {
    use iced_widget::button::{Status, Style};

    let [rest, hovered, pressed] = [
        x.header_background,
        x.hover_background,
        x.pressed_background,
    ]
    .map(|fill| fill.map(Background::Color));
    let (label, disabled_label) = (x.label, x.disabled_label);
    let (hover_label, pressed_label) = (x.hover_label, x.pressed_label);
    let opacity = x.disabled_opacity;
    // Dimmed once: a disabled fill other than at rest is drawn as stated.
    let disabled = x
        .disabled_background
        .filter(|fill| Some(*fill) != x.header_background)
        .or(x.header_background.map(|fill| faded(fill, opacity)))
        .map(Background::Color);

    // The header draws no outline: a stated frame is `expander_frame`'s, a
    // stated absence of one is none, and where the theme states nothing no
    // platform outlines a header alone. Its colour, which no width shows, is
    // the frame's.
    let border = Border {
        width: 0.0,
        ..x.border
            .or(iced_widget::container::Style::default().border)
            .over(Color::TRANSPARENT)
    };

    move |_theme, status| {
        let iced = Style::default();
        // A label the theme leaves unstated is iced's own header's,
        // `button::Style::default()`'s in every status (spec §10, rule 0).
        let [label, hover_label, pressed_label, disabled_label] =
            [label, hover_label, pressed_label, disabled_label]
                .map(|label| label.unwrap_or(iced.text_color));
        // A hovered or pressed fill the theme states nothing for is as
        // [`in_state`] gives it against iced's own for the header,
        // `button::Style::default()` in every status: the one at rest.
        let own = |fill: Option<Background>| {
            in_state(fill.map(Some), rest, (iced.background, iced.background))
        };
        let (background, text_color, border) = match status {
            Status::Active => (rest, label, border),
            Status::Hovered => (own(hovered), hover_label, border),
            Status::Pressed => (own(pressed), pressed_label, border),
            Status::Disabled => (disabled, disabled_label, faded_border(border, opacity)),
        };
        Style {
            background,
            text_color,
            border,
            shadow: iced.shadow,
            snap: iced.snap,
        }
    }
}

/// [`crate::styles::expander_frame`] of what it reads.
pub(crate) fn expander_frame_from(
    x: &ExpanderSource,
) -> impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<> {
    use iced_widget::container::Style;

    // The frame's fill, its stroke laid over it by its alignment, and its
    // shadow, where the theme states each, are drawn with the frame alone.
    let framed = matches!(x.frame_enabled, Some(true));
    let fill = x.background.filter(|_| framed);
    // Each property the theme leaves unstated is iced's own container's.
    let outline = x.border.or(Style::default().border);
    let border = Border {
        width: if framed { outline.width } else { 0.0 },
        ..outline.over(fill.unwrap_or(Color::TRANSPARENT))
    };
    let shadow = x.shadow.filter(|_| framed);

    move |_theme| {
        let iced = Style::default();
        Style {
            text_color: iced.text_color,
            background: fill.map(Background::Color).or(iced.background),
            border,
            shadow: shadow.unwrap_or(iced.shadow),
            snap: iced.snap,
        }
    }
}

/// The fill of a pane of a pane grid, for [`crate::styles::pane`]: the
/// window's `background`, else the theme's base style's, as
/// [`application_from`] paints the window.
pub(crate) fn pane_from(
    background: Option<Color>,
) -> impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<> {
    use iced_core::theme::Base;
    use iced_widget::container::Style;

    move |theme| Style {
        background: Some(Background::Color(
            background.unwrap_or(theme.base().background_color),
        )),
        ..Style::default()
    }
}

/// The fill under a pane grid as a container's style, for the contract's
/// walk of [`crate::widgets::pane_grid_lines`]: `line` where the gaps
/// between its panes are drawn as lines; nothing, as iced draws no split at
/// rest, where `None`.
#[cfg(all(test, feature = "iced_aw"))]
pub(crate) fn pane_grid_lines_from(
    line: Option<Color>,
) -> impl Fn(&Theme) -> iced_widget::container::Style + Clone + use<> {
    use iced_widget::container::Style;

    move |_theme| Style {
        background: line.map(Background::Color),
        ..Style::default()
    }
}

/// [`crate::styles::application`] of the window's background; `None` where the theme
/// leaves it unstated, the base style's then (spec §10, rule 0).
pub(crate) fn application_from(
    background: Option<Color>,
) -> impl Fn(&Theme) -> iced_core::theme::Style + Clone + use<> {
    use iced_core::theme::{Base, Style};

    move |theme| {
        let base = theme.base();
        Style {
            background_color: background.unwrap_or(base.background_color),
            text_color: base.text_color,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::composite_over;
    use iced_core::Color;

    /// How far apart two orders of the same composite may land in f32.
    ///
    /// `over(over(l, b), surface)` and `over(l, over(b, surface))` are the
    /// same number in exact arithmetic and differ only by rounding. One
    /// channel of one composite costs at most eight roundings -- `1 - a`, the
    /// two products, their sum, the alpha sum and the division -- and each
    /// order performs two composites, so at most sixteen roundings of at most
    /// half an ulp each. An ulp of the channel range `[0, 1]` is
    /// `f32::EPSILON` at its top end, which puts the bound at
    /// `16 * f32::EPSILON`, about `1.9e-6`.
    const COMPOSITE_ULPS: f32 = 16.0 * f32::EPSILON;

    /// Whether two colours agree channel by channel to within `tolerance`.
    fn within(a: Color, b: Color, tolerance: f32) -> bool {
        (a.r - b.r).abs() <= tolerance
            && (a.g - b.g).abs() <= tolerance
            && (a.b - b.b).abs() <= tolerance
            && (a.a - b.a).abs() <= tolerance
    }

    /// WinUI 3's button fills over its window, light then dark
    /// (`docs/platform-facts.md` §2.3, `background_color` and
    /// `active_background`; §2.1.3, `background_color`): the rest fill
    /// `ControlFillColorDefault` (`#B3FFFFFF`, `#0FFFFFFF`), the pressed
    /// `ControlFillColorTertiary` (`#4DF9F9F9`, `#08FFFFFF`) and the window's
    /// `SolidBackgroundFillColorBase` (`#F3F3F3`, `#202020`).
    fn winui() -> [(Color, Color, Color); 2] {
        [
            (
                Color::from_rgba8(0xff, 0xff, 0xff, 0xb3 as f32 / 255.0),
                Color::from_rgba8(0xf9, 0xf9, 0xf9, 0x4d as f32 / 255.0),
                Color::from_rgb8(0xf3, 0xf3, 0xf3),
            ),
            (
                Color::from_rgba8(0xff, 0xff, 0xff, 0x0f as f32 / 255.0),
                Color::from_rgba8(0xff, 0xff, 0xff, 0x08 as f32 / 255.0),
                Color::from_rgb8(0x20, 0x20, 0x20),
            ),
        ]
    }

    /// Layers translucent and opaque: WinUI's four translucent fills, a
    /// half black, and two opaque colours.
    fn layers() -> Vec<Color> {
        let mut layers: Vec<Color> = winui()
            .into_iter()
            .flat_map(|(rest, pressed, _)| [rest, pressed])
            .collect();
        layers.extend([
            Color::from_rgba(0.0, 0.0, 0.0, 0.5),
            Color::from_rgb8(0x3d, 0xae, 0xe9),
            Color::BLACK,
        ]);
        layers
    }

    /// Source-over holds its four properties: (a) a visible layer over
    /// nothing is the layer; (b) over an opaque base it is the plain mix
    /// that the formula generalises, computed here; (c) an opaque layer
    /// hides whatever is under it; (d) a translucent layer over a
    /// translucent base associates, so stacking WinUI's pressed fill on its
    /// rest fill and painting the pair on the window gives what painting the
    /// rest fill on the window and then the pressed fill gives.
    #[test]
    fn compositing_holds_its_four_properties() {
        let opaque_bases = [
            Color::WHITE,
            Color::from_rgb8(0xf3, 0xf3, 0xf3),
            Color::from_rgb8(0x20, 0x20, 0x20),
        ];
        let translucent_bases = [
            Color::from_rgba(0.2, 0.4, 0.6, 0.3),
            Color::from_rgba8(0xff, 0xff, 0xff, 0xb3 as f32 / 255.0),
        ];
        let mut opaque_layers = 0;
        for layer in layers() {
            // (a) A fully transparent layer is excluded, and the property is
            // false for one: it adds nothing, so the base comes back rather
            // than the layer's own channels.
            assert!(layer.a > 0.0, "{layer:?}");
            assert_eq!(
                composite_over(layer, Color::TRANSPARENT),
                layer,
                "(a) {layer:?}"
            );

            // (b)
            for base in opaque_bases {
                let mix = |l: f32, b: f32| l * layer.a + b * (1.0 - layer.a);
                let expected = Color {
                    r: mix(layer.r, base.r),
                    g: mix(layer.g, base.g),
                    b: mix(layer.b, base.b),
                    a: 1.0,
                };
                assert_eq!(
                    composite_over(layer, base),
                    expected,
                    "(b) {layer:?} over {base:?}"
                );
            }

            // (c)
            if layer.a == 1.0 {
                opaque_layers += 1;
                for base in opaque_bases
                    .into_iter()
                    .chain(translucent_bases)
                    .chain([Color::TRANSPARENT])
                {
                    assert_eq!(
                        composite_over(layer, base),
                        layer,
                        "(c) {layer:?} over {base:?}"
                    );
                }
            }
        }
        assert_eq!(opaque_layers, 2, "(c) runs on both opaque layers");

        // (d)
        let translucent = |x: Color| x.a > 0.0 && x.a < 1.0;
        for (rest, pressed, window) in winui() {
            assert!(translucent(rest) && translucent(pressed) && window.a == 1.0);
            let stacked = composite_over(composite_over(pressed, rest), window);
            let painted = composite_over(pressed, composite_over(rest, window));
            assert!(
                within(stacked, painted, COMPOSITE_ULPS),
                "(d) does not associate: (pressed over rest) over the window is {stacked:?}, \
                 pressed over (rest over the window) is {painted:?}"
            );
        }
    }
}
