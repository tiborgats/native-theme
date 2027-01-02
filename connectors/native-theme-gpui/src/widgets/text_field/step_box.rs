//! A number field's step buttons beside each other (`input.step_buttons`
//! `Row`) and the box of each (`input.step_button`), under its glyph.

use gpui::{
    App, InteractiveElement as _, IntoElement, Length, ParentElement as _, RenderOnce, Styled as _,
    Window, div, px, relative, rems,
};
use gpui_base::Placement;
use native_theme::{
    CornerRadius, Corners, Paint, PartStated, PartStyle, ResolvedTheme, StepButtons, Stroke,
    WidgetState,
};

use super::super::interaction::Toolkit;
use super::super::sidebar::mirrored;
use super::{FrameParts, PartFrame};
use crate::Mapped;

/// The home of a step button's box.
const HOME: &str = "input.step_button";

/// Whether `r` states the step buttons beside each other.
pub(super) fn is_row(r: &ResolvedTheme) -> bool {
    r.input.step_buttons == Some(StepButtons::Row)
}

/// The room the two take from the value at the trailing end, `column` being
/// `input.step_column`: both widths and their distance from the field's
/// edge, else two of component's `min_w_8`.
pub(super) fn room(column: Option<[f32; 3]>) -> Length {
    match column {
        Some([from_edge, width, _]) => px(from_edge + width + width).into(),
        None => rems(4.).into(),
    }
}

/// `button` beside the other one, touching it, at the trailing end of the
/// field, the left where `rtl`: the increment (`to` the top) at the end and
/// the decrement before it, each as large as `column` states, in the middle
/// of the field's height, else `w_8` wide and as high as the field.
pub(super) fn beside(
    button: gpui_base::Button,
    to: Placement,
    rtl: bool,
    column: Option<[f32; 3]>,
) -> gpui_base::Button {
    let last = to == Placement::Top;
    let button = button.absolute().top_0().bottom_0();
    let (end, button): (Length, _) = match column {
        Some([from_edge, width, height]) => {
            let end = if last { from_edge } else { from_edge + width };
            let button = button.w(px(width)).h(px(height)).max_h(relative(1.));
            (px(end).into(), button.my_auto())
        }
        None => (rems(if last { 0. } else { 2. }).into(), button.w_8()),
    };
    if rtl {
        button.left(end)
    } else {
        button.right(end)
    }
}

/// The looks of a step button's box: in the field's state, and where the
/// value stands at the button's bound.
#[derive(Clone)]
pub(super) struct StepBox {
    open: FrameParts,
    bound: FrameParts,
    /// The radius at which a box at the field's end stays inside the
    /// field's own corners; `None` where the theme does not tell it.
    outer: Option<f32>,
}

impl StepBox {
    /// `r`'s for a field at `state`, `part` giving the box at a state as it
    /// is drawn; `None` where the theme states no fill and no line of it.
    pub(super) fn of(
        r: &ResolvedTheme,
        state: WidgetState,
        part: impl Fn(WidgetState) -> PartStyle + Copy,
    ) -> Option<Self> {
        let answers = Toolkit::input(r) == Some(Toolkit::Qt);
        let inert = |state| FrameParts::inert(state, answers, part);
        let open = if state.contains(WidgetState::DISABLED) {
            inert(state)
        } else {
            FrameParts::pointed(state, part)
        };
        let bound = inert(state | WidgetState::DISABLED);
        let drawn = PartStated::FILL | PartStated::STROKE;
        [&open.rest, &open.hovered, &open.pressed, &bound.rest]
            .iter()
            .any(|part| part.stated.intersects(drawn))
            .then(|| Self {
                open,
                bound,
                outer: outer_radius(r),
            })
    }

    /// Whether the box of each button can be drawn, `row` telling that they
    /// stand beside each other.
    ///
    /// # Errors
    ///
    /// `input.step_button` where gpui cannot draw one in one of its looks.
    pub(super) fn drawable(&self, row: bool) -> Mapped<()> {
        for to in [Placement::Top, Placement::Bottom] {
            let face = self.of_button(to, false, row);
            face.frames(&self.open)?;
            face.frames(&self.bound)?;
        }
        Ok(())
    }

    /// The box of the increment (`to` the top) or the decrement, a child of
    /// its button to lay before the glyph. It is the one at the bound where
    /// the button's text has a background, [`at_bound`]'s.
    pub(super) fn of_button(&self, to: Placement, rtl: bool, row: bool) -> StepFace {
        let corners = self.outer.and_then(|round| {
            let (top, foot) = match (row, to) {
                (true, Placement::Top) => (round, round),
                (true, _) => return None,
                (false, Placement::Top) => (round, 0.0),
                (false, _) => (0.0, round),
            };
            Some(if rtl {
                CornerRadius::PerCorner {
                    top_left: top,
                    top_right: 0.0,
                    bottom_right: 0.0,
                    bottom_left: foot,
                }
            } else {
                CornerRadius::PerCorner {
                    top_left: 0.0,
                    top_right: top,
                    bottom_right: foot,
                    bottom_left: 0.0,
                }
            })
        });
        StepFace {
            looks: self.clone(),
            corners,
            rtl,
        }
    }
}

/// `style`, a step button's disabled one, telling the button's box that the
/// value stands at its bound: gpui-base alone judges that for a field of the
/// application's own state. A step button has no text, and the background
/// its text is given is clear.
pub(super) fn at_bound<S: gpui::Styled>(style: S) -> S {
    style.text_bg(gpui::transparent_black())
}

/// The field's own radius at rest less the larger of the two distances at
/// which the buttons stand from its edges: a box so round at the field's
/// corner lies inside it. Without a stated place they stand at the edges.
fn outer_radius(r: &ResolvedTheme) -> Option<f32> {
    let field = r.input.field(WidgetState::NONE);
    let radius = crate::radius_of(&field).filter(|radius| radius.is_finite())?;
    let Some([from_edge, _, height]) = r.input.step_column else {
        return Some(radius);
    };
    let above = (field.min_size[1]? - height) / 2.0;
    let left = radius - from_edge.max(above);
    (left > 0.0).then_some(left)
}

/// `parts`, each look changed by `change`.
fn each(parts: &FrameParts, change: impl Fn(PartStyle) -> PartStyle) -> FrameParts {
    FrameParts {
        rest: change(parts.rest.clone()),
        hovered: change(parts.hovered.clone()),
        pressed: change(parts.pressed.clone()),
    }
}

/// `part`'s fill alone, its corners round as `radius`.
fn rounded_fill(mut part: PartStyle, radius: CornerRadius) -> PartStyle {
    part.stroke = Stroke::None;
    part.corners = Corners {
        radius,
        ..Corners::NONE
    };
    part.stated = part.stated.difference(PartStated::STROKE) | PartStated::CORNERS;
    part
}

/// `part`'s line alone.
fn line_alone(mut part: PartStyle) -> PartStyle {
    part.fill = Paint::None;
    part.shadows = None;
    part.stated = part
        .stated
        .difference(PartStated::FILL | PartStated::SHADOWS);
    part
}

/// [`StepBox::of_button`]'s element.
#[derive(IntoElement)]
pub(super) struct StepFace {
    looks: StepBox,
    /// The corners of a box whose theme states none.
    corners: Option<CornerRadius>,
    rtl: bool,
}

impl StepFace {
    /// The frames that draw the box in the looks `parts`, the lower first.
    fn frames(&self, parts: &FrameParts) -> Mapped<Vec<PartFrame>> {
        let rtl = self.rtl;
        let parts = each(parts, |part| if rtl { mirrored(part) } else { part });
        let frame = |id: &'static str, parts: &FrameParts| -> Mapped<PartFrame> {
            Ok(PartFrame::answering(id, parts, HOME)?.absolute().inset_0())
        };
        let states_corners = parts.rest.stated.contains(PartStated::CORNERS);
        match self.corners.filter(|_| !states_corners) {
            // A line on some sides only has no round corner, so it is drawn
            // over the round fill and not round it.
            Some(radius) => Ok(vec![
                frame("box", &each(&parts, |part| rounded_fill(part, radius)))?,
                frame("box-line", &each(&parts, line_alone))?,
            ]),
            None => Ok(vec![frame("box", &parts)?]),
        }
    }
}

impl RenderOnce for StepFace {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let parts = match window.text_style().background_color {
            Some(_) => &self.looks.bound,
            None => &self.looks.open,
        };
        // A box that cannot be drawn has no element ([`StepBox::drawable`]).
        let frames = self.frames(parts).unwrap_or_default();
        div()
            .absolute()
            .inset_0()
            .debug_selector(|| "native-step-box".into())
            .children(frames)
    }
}
