//! How a disabled widget's parts are dimmed ([`Dim`]).

use std::sync::Arc;

use native_theme::{
    Color, ComplexStroke, IconStated, IconStyle, Paint, PartStated, PartStyle, ResolvedTheme,
    ShadowLayer, Stroke, TextStated, TextStyle, WidgetState,
};

use crate::icons::OwnColours;

/// What dims a disabled widget, each part once (docs/platform-facts.md §2.1):
/// where the theme states another look for a part at `DISABLED` than enabled
/// and at rest, that one is final; where it states the same, the widget's
/// opacity dims it. Decided property by property, a part's fill apart from
/// its line. A state without `DISABLED` is the theme's own answer, and no
/// other look is asked for. A label neither dims, the theme stating it no
/// disabled colour and no opacity, takes the theme's disabled text's colour
/// ([`Dim::label`]), but a chosen part's on whose fill that could hardly be
/// read ([`Dim::on`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Dim {
    opacity: Option<f32>,
    /// `colors.disabled_text`, where no opacity dims.
    text: Option<Color>,
}

impl Dim {
    /// By `opacity`, a widget's `disabled_opacity`; by none where it is
    /// unstated, as where a platform dims by its disabled colours alone.
    pub(super) fn by(r: &ResolvedTheme, opacity: Option<f32>) -> Self {
        let opacity = super::disabled_opacity_of(true, opacity);
        let opacity = (opacity < 1.).then_some(opacity);
        Self {
            opacity,
            text: opacity.is_none().then_some(r.colors.disabled_text),
        }
    }

    /// Of a widget with no `disabled_opacity` of its own: by the theme's.
    pub(super) fn of(r: &ResolvedTheme) -> Self {
        Self::by(r, Some(r.colors.disabled_opacity))
    }

    /// This for the label of `part` at `state`, which lies over `ground`.
    /// The theme's disabled text's colour is made for the plain ground: a
    /// chosen part (`SELECTED`, `CHECKED`) whose fill it could hardly be
    /// read on ([`hardly_read`]) keeps its own label.
    pub(super) fn on(
        mut self,
        state: WidgetState,
        ground: Option<Color>,
        part: impl Fn(WidgetState) -> PartStyle,
    ) -> Self {
        let chosen = WidgetState::SELECTED | WidgetState::CHECKED;
        if let (Some(text), Some(ground)) = (self.text, ground)
            && state.contains(WidgetState::DISABLED)
            && state.intersects(chosen)
        {
            let resting = state.difference(chosen | WidgetState::HOVER | WidgetState::PRESSED);
            let [chosen, resting] = [state, resting].map(|s| filled_over(ground, &part(s)));
            if hardly_read(text, chosen, resting) {
                self.text = None;
            }
        }
        self
    }

    /// The opacity at `state`, for what no stated colour reaches: a picture,
    /// or a colour of gpui-component's in a place the theme leaves unstated.
    pub(super) fn at(self, state: WidgetState) -> Option<f32> {
        self.opacity
            .filter(|_| state.contains(WidgetState::DISABLED))
    }

    /// `own`, a label's colour of gpui-component's in a place the theme
    /// leaves unstated, at `state`: dimmed by the opacity, else the theme's
    /// disabled text's colour.
    pub(super) fn own_label(self, state: WidgetState, own: gpui::Hsla) -> gpui::Hsla {
        match self.text.filter(|_| state.contains(WidgetState::DISABLED)) {
            Some(text) => crate::hsla(text),
            None => super::colour_at(own, self.at(state)),
        }
    }

    /// `text` at `state` before an opacity dims it: in the theme's disabled
    /// text's colour where nothing else tells a disabled label from an
    /// enabled one, the theme stating its colour no rule for `DISABLED`,
    /// alone or with the rest of `state`, and no opacity. A colour that is
    /// the resting one again tells nothing: a rule of another state that
    /// leaves `DISABLED` out gives it too.
    pub(super) fn label(
        self,
        state: WidgetState,
        text: impl Fn(WidgetState) -> TextStyle,
    ) -> TextStyle {
        let mut off = text(state);
        let Some(colour) = self.text.filter(|_| state.contains(WidgetState::DISABLED)) else {
            return off;
        };
        let (disabled, enabled) = (text(WidgetState::DISABLED), text(WidgetState::NONE));
        let on = text(state.difference(WidgetState::DISABLED));
        let ruled = disabled.from_state.contains(TextStated::COLOR)
            || disabled.color != enabled.color
            || (off.color != on.color && off.color != enabled.color);
        if !ruled && off.stated.contains(TextStated::COLOR) {
            off.color = colour;
            off.from_state |= TextStated::COLOR;
        }
        off
    }

    /// `part` at `state` as it is drawn.
    pub(super) fn part(
        self,
        state: WidgetState,
        part: impl Fn(WidgetState) -> PartStyle,
    ) -> PartStyle {
        let mut off = part(state);
        let Some(opacity) = self.at(state) else {
            return off;
        };
        let looks = [
            part(state.difference(WidgetState::DISABLED)),
            part(WidgetState::NONE),
        ];
        if looks.iter().all(|look| look.opacity != off.opacity) {
            return off;
        }
        let same = |alike: fn(&PartStyle, &PartStyle) -> bool| looks.iter().any(|l| alike(l, &off));
        let [fill, stroke, shadows] = [
            same(|a, b| a.fill == b.fill),
            same(|a, b| a.stroke == b.stroke),
            same(|a, b| a.shadows == b.shadows),
        ];
        if fill && off.stated.contains(PartStated::FILL) {
            off.fill = changed_paint(&off.fill, |colour| colour.mul_alpha(opacity));
        }
        if stroke && off.stated.contains(PartStated::STROKE) {
            off.stroke = changed_stroke(&off.stroke, |colour| colour.mul_alpha(opacity));
        }
        if shadows {
            off.shadows = off.shadows.as_ref().map(|layers| {
                let faded = |layer: &ShadowLayer| ShadowLayer {
                    color: layer.color.mul_alpha(opacity),
                    ..*layer
                };
                layers.iter().map(faded).collect()
            });
        }
        off
    }

    /// [`Dim::part`] of a part that lies over gpui-component's own of the
    /// same place, which a dimmed one would show: its fill and its line over
    /// `ground`, the opaque colour that lies under both.
    pub(super) fn part_over(
        self,
        state: WidgetState,
        ground: Option<Color>,
        part: impl Fn(WidgetState) -> PartStyle,
    ) -> PartStyle {
        let mut off = self.part(state, part);
        if self.at(state).is_some()
            && let Some(ground) = ground.filter(|ground| ground.a >= 1.0)
        {
            off.fill = changed_paint(&off.fill, |colour| colour.composite_over(ground));
            off.stroke = changed_stroke(&off.stroke, |colour| colour.composite_over(ground));
        }
        off
    }

    /// `text` at `state` as it is drawn.
    pub(super) fn text(
        self,
        state: WidgetState,
        text: impl Fn(WidgetState) -> TextStyle,
    ) -> TextStyle {
        self.text_beside(state, &text, &text)
    }

    /// [`Dim::text`] of a kind of the widget beside a plain one, whose text
    /// is `plain`: the plain one's at rest stated again for `DISABLED` is no
    /// disabled look.
    pub(super) fn text_beside(
        self,
        state: WidgetState,
        text: impl Fn(WidgetState) -> TextStyle,
        plain: impl Fn(WidgetState) -> TextStyle,
    ) -> TextStyle {
        let mut off = self.label(state, &text);
        let Some(opacity) = self.at(state) else {
            return off;
        };
        let colour = |text: &TextStyle| {
            text.stated
                .contains(TextStated::COLOR)
                .then_some(text.color)
        };
        let shown = colour(&off);
        let resting = colour(&text(state.difference(WidgetState::DISABLED))) == shown
            || colour(&plain(WidgetState::NONE)) == shown;
        if resting {
            off.color = off.color.mul_alpha(opacity);
        }
        off
    }

    /// `icon` at `state` as it is drawn in one colour. Where the theme states
    /// it no colour it takes its label's, dimmed as that is.
    pub(super) fn icon(
        self,
        state: WidgetState,
        icon: impl Fn(WidgetState) -> IconStyle,
    ) -> IconStyle {
        let mut off = icon(state);
        if let Some(opacity) = self.picture(state, icon)
            && off.stated.contains(IconStated::COLOR)
        {
            off.color = off.color.mul_alpha(opacity);
        }
        off
    }

    /// How `icon` at `state` is drawn where it keeps colours of its own.
    pub(super) fn own_colours(
        self,
        state: WidgetState,
        icon: impl Fn(WidgetState) -> IconStyle,
    ) -> OwnColours {
        let mut own = OwnColours::of(&icon(state));
        if let Some(opacity) = self.picture(state, icon) {
            own.opacity = Some(own.opacity.map_or(opacity, |stated| stated * opacity));
        }
        own
    }

    /// The opacity that dims `icon` at `state`; `None` where the theme states
    /// it a disabled look of its own.
    fn picture(self, state: WidgetState, icon: impl Fn(WidgetState) -> IconStyle) -> Option<f32> {
        let opacity = self.at(state)?;
        let drawn = |state| {
            let icon = icon(state);
            let has = |bit| icon.stated.contains(bit);
            (
                has(IconStated::COLOR).then_some(icon.color),
                has(IconStated::OPACITY).then_some(icon.opacity),
                has(IconStated::RENDERING_MODE).then_some(icon.rendering_mode),
            )
        };
        let off = drawn(state);
        let resting = drawn(state.difference(WidgetState::DISABLED)) == off
            || drawn(WidgetState::NONE) == off;
        resting.then_some(opacity)
    }
}

/// The contrast ratio a disabled text keeps on a chosen fill to be read
/// there, whatever it has on the resting ground.
const READ: f32 = 2.0;

/// The share of its contrast on the resting ground a disabled text keeps on
/// a chosen fill to be read as well there: a tolerance, not a look.
const AS_WELL: f32 = 0.9;

/// Whether `text` could hardly be read on the fill `chosen` where it can on
/// `resting`, both as they are drawn: its contrast there is under [`READ`]
/// and under [`AS_WELL`] of its contrast on `resting`.
pub(super) fn hardly_read(text: Color, chosen: Color, resting: Color) -> bool {
    let contrast = |ground| text.composite_over(ground).contrast_ratio(ground);
    let on = contrast(chosen);
    on < READ && on < AS_WELL * contrast(resting)
}

/// The window's background with the fills of `parts` over it, each over the
/// one before: what lies under a part in them.
pub(super) fn ground_of<const N: usize>(r: &ResolvedTheme, parts: [PartStyle; N]) -> Option<Color> {
    let window = r.colors.window.background?;
    Some(parts.iter().fold(window, filled_over))
}

/// `part`'s fill as it shows over `ground`, `ground` where it has none.
pub(super) fn filled_over(ground: Color, part: &PartStyle) -> Color {
    part.fill
        .fallback_color()
        .filter(|_| part.stated.contains(PartStated::FILL))
        .map_or(ground, |fill| fill.composite_over(ground))
}

/// `paint` in `change` of the one colour it is drawn in
/// ([`Paint::fallback_color`]), as it is where it has none.
fn changed_paint(paint: &Paint, change: impl Fn(Color) -> Color) -> Paint {
    match paint.fallback_color() {
        Some(colour) => Paint::Solid(change(colour)),
        None => paint.clone(),
    }
}

fn changed_stroke(stroke: &Stroke, change: impl Fn(Color) -> Color) -> Stroke {
    match stroke {
        Stroke::None => Stroke::None,
        Stroke::Uniform {
            width,
            color,
            align,
        } => Stroke::uniform_aligned(*width, change(*color), *align),
        Stroke::Complex(sides) => {
            let mut sides = ComplexStroke::clone(sides);
            for side in [
                &mut sides.top,
                &mut sides.right,
                &mut sides.bottom,
                &mut sides.left,
            ] {
                side.paint = changed_paint(&side.paint, &change);
            }
            Stroke::Complex(Arc::new(sides))
        }
    }
}
