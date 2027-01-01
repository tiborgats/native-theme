//! The line a focus indicator of kind `FocusKind::Underline` draws under a
//! text box (native-theme `FocusKind::Underline`): a focused tab's under its
//! label (kde-more.md K164), an expander's under its title (K201).

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    App, Bounds, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Styled,
    Window, canvas, div, point, px, size,
};
use native_theme::{
    FocusIndicator, FocusKind, FocusTrigger, PartStated, PartStyle, ResolvedTheme, Stroke,
    WidgetState, fade_states,
};

use super::frame::{Clocks, Runs, device_scale, round_half_toward_zero, snapped_stroke, thin_pen};
use super::ring_stay::{Stay, staying_line};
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
    /// `layout.raster_rule`: whether below scale 1 the line is Qt's thin
    /// pen ([`thin_pen`]).
    raster_rule: Option<native_theme::RasterRule>,
    /// How long it stays after the last key press, its `timeout_ms`, as
    /// [`shown`](Self::shown) and [`fading`](Self::fading) read it; `None`
    /// where it stays.
    stay: Option<Stay>,
}

impl Underline {
    /// The line `f` states, drawn by the theme's `raster_rule`: `None` where
    /// it is no underline, or its stroke is none, per side, or of a width
    /// that is not positive, or its width or offset is not finite.
    pub(super) fn of(
        f: &FocusIndicator,
        raster_rule: Option<native_theme::RasterRule>,
    ) -> Option<Self> {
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
            raster_rule,
            stay: None,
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
        let line = Self {
            stay: Stay::of(f, Some(by_key)),
            ..Self::of(f, r.layout.raster_rule)?
        };
        (by_key || !keyboard_only(f)).then_some(line)
    }

    /// The line [`Self::shown`] gives, its colour by how far it has come or
    /// gone where the part states a fade for its focus (native-theme's
    /// shared specification §2.5, R13): `focus` is whether the part has the
    /// focus now and by a key, `at` the rest of its state, and `clocks` the
    /// fades' progress, kept from frame to frame and to be read in each one.
    /// `None` where there is nothing to draw.
    pub(super) fn fading(
        r: &ResolvedTheme,
        (focus, at): (Option<bool>, WidgetState),
        homes: RingHomes,
        part: impl Fn(&ResolvedTheme, WidgetState) -> PartStyle,
        clocks: &Clocks,
        window: &mut Window,
        cx: &App,
    ) -> Option<Self> {
        let state = focus.map_or(WidgetState::NONE, focus_state) | at;
        let now = part(r, state);
        let states = now.stated_fades().and_then(|fades| {
            let runs = Runs::of(fades);
            let drawn = clocks.sample(&runs, state, None, window, cx);
            fade_states(runs.fades(), state, PartStated::FOCUS, &drawn)
        });
        // Leaving, the line is the one it was drawn as: the focused part's.
        let held = part(r, focus_state(focus != Some(false)) | at);
        let (f, _) = part_focus(r, &held, homes)?;
        let line = Self::of(f, r.layout.raster_rule)?;
        let shows = if keyboard_only(f) {
            WidgetState::FOCUS_VISIBLE
        } else {
            WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE
        };
        let states = states.unwrap_or_else(|| vec![(state, 1.0)]);
        let lined = |state: WidgetState| state.intersects(shows);
        if !states.iter().any(|(state, _)| lined(*state)) {
            return None;
        }
        let share: f32 = states
            .into_iter()
            .filter(|(state, _)| lined(*state))
            .map(|(_, weight)| weight)
            .sum();
        Some(Self {
            color: line.color.opacity(share),
            stay: Stay::of(f, focus),
            ..line
        })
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
    ///
    /// A line narrower than a device pixel (below scale 1), where the theme
    /// paints by Qt's raster engine, is drawn as Qt draws a pen: one device
    /// row on floor(scale × c), c the logical row
    /// the line lies on at scale 1 (the widget's top and the line's place
    /// below it, rounded as at scale 1), at the share `width × scale` of its
    /// colour ([`thin_pen`]), from column floor(scale × L) to floor(scale ×
    /// R), L and R the box's columns at scale 1, cut to the widget's device
    /// box: none where that row lies outside it (kde-more.md K164, K201,
    /// K252, K341; rulings 'below scale 1', parts 1 and 2: floor(26 s) in 8
    /// of 8 readings a scale). The second of the pair is the share of the
    /// colour the line is drawn at, 1 above.
    pub(super) fn rect(
        self,
        text: Bounds<Pixels>,
        widget: Bounds<Pixels>,
        scale: f32,
    ) -> Option<(Bounds<Pixels>, f32)> {
        let device = |logical: f32| (logical * scale + 0.5).floor();
        let half = self.width / 2.0;
        let (from, to) = (
            f32::from(text.left()).floor(),
            f32::from(text.right()).ceil(),
        );
        let (left, right) = (from - half, to + half);
        let centre = f32::from(text.bottom()).ceil() + self.offset;
        let clip = [widget.top(), widget.right(), widget.bottom(), widget.left()]
            .map(|edge| device(f32::from(edge)));
        // The line's row at scale 1 counted from the widget's top, which
        // gpui lays on a whole device pixel, not a whole logical one.
        let top = f32::from(widget.top());
        // A whole number of logical pixels in `f32` can come out a few bits
        // over: rounded up from a thousandth below.
        let below = (f32::from(text.bottom()) - top - 1e-3).ceil() + self.offset - half;
        let down = (below + 0.5).floor();
        // From the widget's top, whose device row the `f32` top times the
        // scale can fall just short of.
        if let Some(pen) = thin_pen(self.raster_rule, top, down, self.width, scale) {
            let s = device_scale(scale);
            let row = (s * f64::from(pen.start)).round();
            let first = (s * f64::from(from)).floor();
            let after = (s * f64::from(to)).floor() + 1.0;
            let clip = clip.map(f64::from);
            let (left, right) = (first.max(clip[3]), after.min(clip[1]));
            let inside = row >= clip[0] && row < clip[2] && right > left;
            return inside.then(|| {
                let at = |device: f64| px((device / s) as f32);
                (
                    Bounds::from_corners(point(at(left), at(row)), point(at(right), at(row + 1.0))),
                    pen.share,
                )
            });
        }
        let line = [centre - half, right, centre + half, left].map(device);
        let [top, right, bottom, left] = [
            line[0].max(clip[0]),
            line[1].min(clip[1]),
            line[2].min(clip[2]),
            line[3].max(clip[3]),
        ];
        (scale > 0.0 && right > left && bottom > top).then(|| {
            (
                Bounds::new(
                    point(px(left / scale), px(top / scale)),
                    size(px((right - left) / scale), px((bottom - top) / scale)),
                ),
                1.0,
            )
        })
    }

    /// An absolute box over the widget, as large as its box, that paints the
    /// line under the text box `text` keeps ([`text_box`]), clipped to the
    /// widget's box. `border` is the widget's border, top, right, bottom,
    /// left, which an absolute child is laid inside of.
    pub(super) fn painter(self, text: TextBox, border: [Pixels; 4]) -> impl IntoElement {
        self.painter_of(text, border, None)
    }

    /// [`painter`](Self::painter) for a text box centred in its room, as a
    /// tab's label's (native-theme `FocusKind::Underline`; Breeze's,
    /// kde-more.md K252): the line is laid under a box of the text's size
    /// centred in the widget's box inset by `room`, top, right, bottom,
    /// left, not under the place the text was drawn at, which its baseline
    /// moves. The widget's box is its outer one ([`outer_box`]). Below
    /// scale 1, where [`rect`](Self::rect) takes the line's row at scale 1
    /// (the theme painting by Qt's raster engine), and `stated` gives the
    /// widget's height and the text's line as the theme states them, the box
    /// is centred down from the widget's top in that height and is that line
    /// high, as at scale 1, not in the box gpui laid on device pixels, and
    /// the line is cut to the widget's box reaching down to the device row
    /// that height ends in (KQ-29.18: at 0.2 gpui lays a tab 30 high whose
    /// stated height is 30 to 34, and KDE's line lies on its row 6 under
    /// 12.5 to 14 pt). A line under the laid box is drawn past the mask of
    /// the row it stands in, over its layer and under that layer's popups,
    /// and only where that mask ends no higher than the laid box.
    pub(super) fn centred_painter(
        self,
        text: TextBox,
        border: [Pixels; 4],
        room: [Pixels; 4],
        stated: Option<[f32; 2]>,
    ) -> impl IntoElement {
        self.painter_of(text, border, Some((room, stated)))
    }

    fn painter_of(
        self,
        text: TextBox,
        border: [Pixels; 4],
        room: Option<([Pixels; 4], Option<[f32; 2]>)>,
    ) -> impl IntoElement {
        let line = canvas(
            move |widget, window: &mut Window, cx: &mut App| {
                let boxed = text.get()?;
                let scale = window.scale_factor();
                let (boxed, widget, reach) = match room {
                    Some(([top, right, bottom, left], stated)) => {
                        let widget = outer_box(widget, border, scale);
                        let centred = |start: Pixels,
                                       end: Pixels,
                                       room_start: Pixels,
                                       room_end: Pixels,
                                       size: Pixels| {
                            let from = f32::from(start) + f32::from(room_start);
                            let room = f32::from(end) - f32::from(room_end) - from;
                            from + (room - f32::from(size)) / 2.0
                        };
                        let x =
                            centred(widget.left(), widget.right(), left, right, boxed.size.width);
                        let qt = self.raster_rule == Some(native_theme::RasterRule::QtRaster);
                        let (widget, bottom_edge, high, reach) = match stated {
                            Some([height, line]) if qt && scale < 1.0 => {
                                let foot = f32::from(widget.top()) + height;
                                let laid = px((foot * scale).ceil() / scale).max(widget.bottom());
                                let stated = Bounds::from_corners(
                                    widget.origin,
                                    point(widget.right(), laid),
                                );
                                (stated, px(foot), px(line), Some((widget.bottom(), laid)))
                            }
                            _ => (widget, widget.bottom(), boxed.size.height, None),
                        };
                        let y = centred(widget.top(), bottom_edge, top, bottom, high);
                        (
                            Bounds::new(point(px(x), px(y)), size(boxed.size.width, high)),
                            widget,
                            reach,
                        )
                    }
                    None => (boxed, widget, None),
                };
                let (rect, share) = self.rect(boxed, widget, scale)?;
                let color = Hsla {
                    a: self.color.a * share,
                    ..self.color
                };
                // A line under the box gpui laid, inside the stated one, lies
                // outside the mask of the row the widget stands in (gpui's
                // `Style::overflow_mask` cuts down as well as across): drawn
                // after the frame, over the layer it stands in and under its
                // popups, in that mask reaching down to the stated box. Only
                // where the mask ends at the laid box's foot or below it, not
                // where a scrolled view ends the mask higher up.
                let mask = window.content_mask().bounds;
                match reach {
                    Some((laid, foot))
                        if rect.bottom() > mask.bottom()
                            && f32::from(mask.bottom()) >= f32::from(laid) - 1e-3 =>
                    {
                        let mask = gpui::ContentMask {
                            bounds: Bounds::from_corners(
                                mask.origin,
                                point(mask.right(), foot.max(mask.bottom())),
                            ),
                        };
                        let mut line = canvas(
                            |_, _, _| (),
                            move |_, (), window: &mut Window, _| {
                                window.paint_quad(gpui::fill(rect, color));
                            },
                        )
                        .into_any_element();
                        line.layout_as_root(gpui::AvailableSpace::min_size(), window, cx);
                        let priority = super::popup::priority().saturating_sub(1);
                        window.defer_draw(line, widget.origin, priority, Some(mask));
                        None
                    }
                    _ => Some((rect, color)),
                }
            },
            |_, quad, window: &mut Window, _| {
                if let Some((rect, color)) = quad {
                    window.paint_quad(gpui::fill(rect, color));
                }
            },
        )
        .absolute()
        .top(px(-f32::from(border[0])))
        .right(px(-f32::from(border[1])))
        .bottom(px(-f32::from(border[2])))
        .left(px(-f32::from(border[3])));
        staying_line(self.stay, line)
    }
}

/// The widget's outer box, from `laid`, the box of an absolute child of it
/// inset outward by its `border`, top, right, bottom, left, at `scale`:
/// gpui lays a border at least one device pixel wide (`snapped_stroke`),
/// and the child inside it then lies that much less the border's own width
/// further in, on whole device pixels, as the widget's outer edges do
/// (below 1/2 a 1 px border lies a device pixel in: at 0.2 a tab's top 50
/// gives the child's 55).
fn outer_box(laid: Bounds<Pixels>, border: [Pixels; 4], scale: f32) -> Bounds<Pixels> {
    if !(scale.is_finite() && scale > 0.0) {
        return laid;
    }
    let [top, right, bottom, left] = border.map(|width| {
        let width = f32::from(width);
        round_half_toward_zero((snapped_stroke(width, scale) - width) * scale) / scale
    });
    let edge = |at: Pixels, by: f32| px(f32::from(at) + by);
    Bounds::from_corners(
        point(edge(laid.left(), -left), edge(laid.top(), -top)),
        point(edge(laid.right(), right), edge(laid.bottom(), bottom)),
    )
}

/// Whether `f` is drawn for a focus that followed a key press alone: an
/// unstated trigger is the control's own, keyboard only.
fn keyboard_only(f: &FocusIndicator) -> bool {
    f.trigger
        .is_none_or(|trigger| trigger == FocusTrigger::KeyboardOnly)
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
