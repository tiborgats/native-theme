//! The indicator of a check box or a radio button whose theme states how it is painted or how
//! it changes: its fill and line pass by pass (`native_theme::indicator_passes`), and how far
//! its check has come (the 0.8.3 shared specification, "How a stated indicator transition is
//! drawn"; `docs/todo_v0.8.3_correct-values-facts/kde-more.md` K178, K179, K211).

use native_theme_egui::native_theme::{
    FadeDrawn, FlagFade, IndicatorFill, IndicatorPass, PartStated, PartStyle, ResolvedTheme,
    Stroke, StrokeAlign, WidgetState,
};
use native_theme_egui::{FlagFades, egui};

use crate::{fade, reads};

/// The states in which an indicator is on.
const ON: WidgetState = WidgetState::CHECKED.union(WidgetState::INDETERMINATE);

/// What an indicator's widget states beside its part: `checked_fill_alpha`, `hover_line_over`.
pub(crate) type Stated = (Option<f32>, Option<bool>);

/// An indicator in one pass.
pub(crate) struct Indicator {
    passes: Vec<IndicatorPass>,
    /// How far on the check is, 0 to 1, while it is on its way; `None` at its end.
    pub(crate) check: Option<f32>,
    /// How far from the line's outer edge a fill ends, as a share of the line's width.
    under_line: f32,
}

/// Where the fill of `part` ends under its line, as a share of the line's width from its outer
/// edge, the part's, which the line lies inside at every alignment: 0 under a line inside the
/// fill, half under one centred on the fill's edge, 1 under one outside it, and where the part
/// states no line of this version's, as egui ends it.
pub(crate) fn under_line(part: &PartStyle) -> f32 {
    let align = match part.stroke.prevailing() {
        Stroke::Uniform { align, .. } => align,
        _ => StrokeAlign::Outside,
    };
    match align {
        StrokeAlign::Inside => 0.0,
        StrokeAlign::Center => 0.5,
        _ => 1.0,
    }
}

/// Whether the theme states of an indicator, `rest` at its base, more than a fill and a line to
/// change at once: then this module paints it, else egui does.
pub(crate) fn stated(rest: &PartStyle, (alpha, over): Stated) -> bool {
    rest.stated_fades().is_some()
        || rest.transition.is_some()
        || alpha.is_some()
        || over == Some(true)
}

impl Indicator {
    /// The indicator of the widget `id` at `state` in this pass, `rest` its part at its base and
    /// `now` the part at `state`, whose transition the check goes by. Call it once per pass, in
    /// every pass the widget is drawn in.
    pub(crate) fn of(
        ctx: &egui::Context,
        id: egui::Id,
        r: &ResolvedTheme,
        (rest, now): (&PartStyle, &PartStyle),
        state: WidgetState,
        (alpha, over): Stated,
    ) -> Self {
        let fades = FlagFades::of(
            ctx,
            (id, None),
            r,
            rest.stated_fades().unwrap_or_default(),
            state,
        );
        // the check's own progress, kept as a fade's is: on while the indicator is in either
        // state; the second tells which of the two it left
        let check = now.transition.map(|transition| {
            [ON, WidgetState::INDETERMINATE].map(|flags| {
                let none = PartStated::default();
                FlagFade::new(flags, WidgetState::NONE, none, FadeDrawn::Both, transition)
            })
        });
        let checks = FlagFades::of(
            ctx,
            (id.with("native_theme_check"), None),
            r,
            check.as_ref().map_or(&[], |check| check.as_slice()),
            state,
        );
        let mixed = if state.intersects(ON) {
            state.contains(WidgetState::INDETERMINATE)
        } else {
            checks.progress(1).is_some()
        };
        let flag = if mixed {
            WidgetState::INDETERMINATE
        } else {
            WidgetState::CHECKED
        };
        let check = checks.progress(0);
        Self {
            passes: fades.indicator_passes(check.map(|c| (flag, c)), alpha, over),
            check,
            under_line: under_line(now),
        }
    }

    /// Paints the fill and the line, pass by pass, in `outline`: `look` the fill and the line of
    /// the indicator at a state ([`Outline::paint`]).
    pub(crate) fn paint(
        &self,
        painter: &egui::Painter,
        outline: Outline,
        look: impl Fn(WidgetState) -> (egui::Color32, egui::Stroke),
    ) {
        let line_at = |states: &[(WidgetState, f32)]| {
            let line = FlagFades::<PartStated>::mix_lines(states, |state| Some(look(state).1));
            line.unwrap_or(egui::Stroke::NONE)
        };
        for pass in &self.passes {
            let line = line_at(&pass.line);
            let fill = match &pass.fill {
                Some(IndicatorFill::Looks(states)) => {
                    FlagFades::<PartStated>::mix_fills(states, |state| Some(look(state).0))
                }
                Some(IndicatorFill::LineColor { states, alpha }) => {
                    Some(line_at(states).color.gamma_multiply(*alpha))
                }
                _ => None,
            };
            let fill = fill.map(|fill| fill.gamma_multiply(pass.opacity));
            let line = egui::Stroke::new(line.width, line.color.gamma_multiply(pass.opacity));
            outline.paint(painter, fill, line, self.under_line);
        }
    }
}

/// The edge of a part this crate paints itself: an indicator, a switch's track or thumb, a
/// slider's handle, a busy bar, a table's frame or the highlight of its row.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Outline {
    Box(egui::Rect, egui::CornerRadius),
    /// Its centre and its radius.
    Circle(egui::Pos2, f32),
}

impl Outline {
    /// A box on the pixels egui's own would lie on
    /// (`TessellationOptions::round_rects_to_pixels`).
    fn snapped(self, painter: &egui::Painter) -> Self {
        use egui::emath::GuiRounding as _;
        let ctx = painter.ctx();
        match self {
            Self::Box(rect, corners) if ctx.tessellation_options(|o| o.round_rects_to_pixels) => {
                Self::Box(rect.round_to_pixels(painter.pixels_per_point()), corners)
            }
            other => other,
        }
    }

    /// Paints `fill` and over it `line` ([`Self::shapes`]).
    pub(crate) fn paint(
        self,
        painter: &egui::Painter,
        fill: Option<egui::Color32>,
        line: egui::Stroke,
        under_line: f32,
    ) {
        painter.extend(self.shapes(painter, fill, line, under_line));
    }

    /// `fill` and over it `line`, as `painter` draws them: the line inside the edge, the fill a
    /// shape of its own, which ends `under_line` of the line's width in from the edge
    /// ([`under_line`]), its corners' radii less by as much. A line narrower than a physical
    /// pixel is one pixel wide at that share of its alpha.
    pub(crate) fn shapes(
        self,
        painter: &egui::Painter,
        fill: Option<egui::Color32>,
        line: egui::Stroke,
        under_line: f32,
    ) -> Vec<egui::Shape> {
        let outline = self.snapped(painter);
        let fill = fill.filter(|fill| *fill != egui::Color32::TRANSPARENT);
        let pixels = line.width * painter.pixels_per_point();
        let drawn = if pixels < 1.0 {
            let width = 1.0 / painter.pixels_per_point();
            egui::Stroke::new(width, line.color.gamma_multiply(pixels))
        } else {
            line
        };
        let fill = fill.map(|fill| outline.filled(under_line * line.width, fill));
        let line = (!line.is_empty()).then(|| outline.lined(drawn));
        fill.into_iter().chain(line).collect()
    }

    /// This shape `inset` from its edge, filled.
    pub(crate) fn filled(self, inset: f32, fill: egui::Color32) -> egui::Shape {
        match self {
            Self::Box(rect, corners) => {
                let (rect, corners) = inset_box(rect, corners, inset);
                egui::epaint::RectShape::filled(rect, corners, fill)
                    .with_round_to_pixels(false)
                    .into()
            }
            Self::Circle(centre, radius) => {
                egui::Shape::circle_filled(centre, (radius - inset).max(0.0), fill)
            }
        }
    }

    /// `line` inside the edge.
    pub(crate) fn lined(self, line: egui::Stroke) -> egui::Shape {
        match self {
            Self::Box(rect, corners) => {
                egui::Shape::rect_stroke(rect, corners, line, egui::StrokeKind::Inside)
            }
            // epaint strokes a circle outside its radius, and draws none whose radius is not above
            // 0 (`tessellator.rs`, `tessellate_circle`): a line as wide as the radius fills it
            Self::Circle(centre, radius) if radius > line.width => {
                egui::Shape::circle_stroke(centre, radius - line.width, line)
            }
            Self::Circle(centre, radius) => egui::Shape::circle_filled(centre, radius, line.color),
        }
    }
}

/// `rect` and its `corners` `inset` from the edge, egui's radii whole points.
pub(crate) fn inset_box(
    rect: egui::Rect,
    corners: egui::CornerRadius,
    inset: f32,
) -> (egui::Rect, egui::CornerRadius) {
    let corner = |radius: u8| (f32::from(radius) - inset).max(0.0).round() as u8;
    let corners = egui::CornerRadius {
        nw: corner(corners.nw),
        ne: corner(corners.ne),
        sw: corner(corners.sw),
        se: corner(corners.se),
    };
    (rect.shrink(inset), corners)
}

/// The fill and the line the theme states of `part`, `own`'s where it states none; those of a
/// disabled widget faded over `ground`, the colour under it, where its cells are
/// ([`fade::fade_as_one`]).
pub(crate) fn look_of(
    ui: &egui::Ui,
    part: &PartStyle,
    own: &egui::style::WidgetVisuals,
    ground: Option<egui::Color32>,
) -> (egui::Color32, egui::Stroke) {
    let stated = reads::fill_of(part, "indicator.fill").ok().flatten();
    let width = reads::stroke_width_of(part).unwrap_or(own.bg_stroke.width);
    let color = reads::stroke_color_of(part);
    let alpha = ui.visuals().disabled_alpha();
    let ground = ground.filter(|_| !ui.is_enabled() && alpha < 1.0);
    let under = ground.map(|ground| ground.blend(stated.unwrap_or(own.bg_fill)));
    let faded = |color: egui::Color32| match ground.zip(under) {
        Some((ground, under)) => fade::faded(ground, under.blend(color), alpha),
        None => color,
    };
    // `own` is faded already
    (
        stated.map_or(own.bg_fill, faded),
        egui::Stroke::new(width, color.map_or(own.bg_stroke.color, faded)),
    )
}

/// Takes the box or the circle and the mark egui would draw out of `ui`'s entries, the label's
/// colour kept: what this crate paints in their place stands alone.
pub(crate) fn hide(ui: &mut egui::Ui, label: egui::Color32) {
    hide_mark(ui, label);
    each_entry(ui.visuals_mut(), |entry| {
        entry.bg_fill = egui::Color32::TRANSPARENT;
        entry.weak_bg_fill = egui::Color32::TRANSPARENT;
        entry.bg_stroke.color = egui::Color32::TRANSPARENT;
    });
}

/// Takes the mark alone out of them, as [`hide`].
pub(crate) fn hide_mark(ui: &mut egui::Ui, label: egui::Color32) {
    let visuals = ui.visuals_mut();
    visuals.override_text_color.get_or_insert(label);
    each_entry(visuals, |entry| {
        entry.fg_stroke.color = egui::Color32::TRANSPARENT;
    });
}

/// `change` made to every entry egui draws a widget's states from.
fn each_entry(visuals: &mut egui::Visuals, change: impl Fn(&mut egui::style::WidgetVisuals)) {
    let w = &mut visuals.widgets;
    for entry in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        change(entry);
    }
}
