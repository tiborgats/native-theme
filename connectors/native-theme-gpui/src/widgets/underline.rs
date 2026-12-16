//! The line a focus indicator of kind `FocusKind::Underline` draws under a
//! text box (native-theme `FocusKind::Underline`): a focused tab's under its
//! label (kde-more.md K164), an expander's under its title (K201).

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Bounds, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Styled, Window,
    canvas, div, point, px, size,
};
use native_theme::{FocusIndicator, FocusKind, FocusTrigger, ResolvedTheme, Stroke, WidgetState};

use super::{RingHomes, focus_state, part_focus};

/// Where an underline's text box is kept between its layout and its paint.
pub(super) type TextBox = Rc<Cell<Option<Bounds<Pixels>>>>;

/// A focus underline as a theme states it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Underline {
    /// The stroke's colour.
    color: Hsla,
    /// The stroke's width: positive and finite.
    width: f32,
    /// How far below the box's lower edge the line's centre lies: finite.
    offset: f32,
}

impl Underline {
    /// The line `f` states: `None` where it is no underline, or its stroke
    /// is none, per side, or of a width that is not positive, or its width or
    /// offset is not finite.
    pub(super) fn of(f: &FocusIndicator) -> Option<Self> {
        if f.kind != FocusKind::Underline {
            return None;
        }
        let Stroke::Uniform { width, color, .. } = f.stroke else {
            return None;
        };
        (width.is_finite() && width > 0.0 && f.offset.is_finite()).then(|| Self {
            color: crate::hsla(color),
            width,
            offset: f.offset,
        })
    }

    /// The line a part draws while it has the focus, `by_key` whether the
    /// focus followed a key press: the underline [`part_focus`] picks for
    /// the part `part` gives at the focused state and `at`, where the theme
    /// shows it for that focus (an unstated trigger is the control's own,
    /// keyboard only, as its ring's).
    pub(super) fn shown(
        r: &ResolvedTheme,
        by_key: bool,
        at: WidgetState,
        homes: RingHomes,
        part: impl FnOnce(&ResolvedTheme, WidgetState) -> native_theme::PartStyle,
    ) -> Option<Self> {
        let part = part(r, focus_state(by_key) | at);
        let (f, _) = part_focus(r, &part, homes)?;
        let line = Self::of(f)?;
        let keyboard_only = f
            .trigger
            .is_none_or(|trigger| trigger == FocusTrigger::KeyboardOnly);
        (by_key || !keyboard_only).then_some(line)
    }

    /// The rectangle the line fills, in logical pixels of the window, under
    /// `text`, the text's box in the window, clipped to `widget`, the
    /// widget's box in the window, at `scale` device pixels to the logical
    /// one; `None` where the clip leaves nothing (native-theme
    /// `FocusKind::Underline`). The box's edges move outward to whole
    /// logical pixels; the line is `width` thick, its centre `offset` below
    /// the box, and reaches `width / 2` past the box on either side. Each
    /// edge of the line and of the clip is multiplied by the scale and
    /// rounded to a whole device pixel, halves up.
    pub(super) fn rect(
        self,
        text: Bounds<Pixels>,
        widget: Bounds<Pixels>,
        scale: f32,
    ) -> Option<Bounds<Pixels>> {
        let device = |logical: f32| (logical * scale + 0.5).floor();
        let half = self.width / 2.0;
        let left = f32::from(text.left()).floor() - half;
        let right = f32::from(text.right()).ceil() + half;
        let centre = f32::from(text.bottom()).ceil() + self.offset;
        let line = [centre - half, right, centre + half, left].map(device);
        let clip = [widget.top(), widget.right(), widget.bottom(), widget.left()]
            .map(|edge| device(f32::from(edge)));
        let [top, right, bottom, left] = [
            line[0].max(clip[0]),
            line[1].min(clip[1]),
            line[2].min(clip[2]),
            line[3].max(clip[3]),
        ];
        (scale > 0.0 && right > left && bottom > top).then(|| {
            Bounds::new(
                point(px(left / scale), px(top / scale)),
                size(px((right - left) / scale), px((bottom - top) / scale)),
            )
        })
    }

    /// An absolute box over the widget, as large as its box, that paints the
    /// line under the text box `text` keeps ([`text_box`]), clipped to the
    /// widget's box. `border` is the widget's border, top, right, bottom,
    /// left, which an absolute child is laid inside of.
    pub(super) fn painter(self, text: TextBox, border: [Pixels; 4]) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |widget, (), window: &mut Window, _| {
                let Some(boxed) = text.get() else {
                    return;
                };
                if let Some(rect) = self.rect(boxed, widget, window.scale_factor()) {
                    window.paint_quad(gpui::fill(rect, self.color));
                }
            },
        )
        .absolute()
        .top(px(-f32::from(border[0])))
        .right(px(-f32::from(border[1])))
        .bottom(px(-f32::from(border[2])))
        .left(px(-f32::from(border[3])))
    }
}

/// An absolute box over a text, as large as it, which keeps the text's box
/// in `text` for an [`Underline::painter`], under the debug selector
/// `selector`.
pub(super) fn text_box(text: TextBox, selector: &'static str) -> impl IntoElement {
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .debug_selector(move || selector.into())
        .child(canvas(move |bounds, _, _| text.set(Some(bounds)), |_, (), _, _| {}).size_full())
}
