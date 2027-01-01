//! The scroll bars egui paints, drawn as the theme states them (the 0.8.3 spec, E13): the shapes
//! `egui::ScrollArea` added for a bar's track and handle are found in their layer once it is
//! shown and rewritten, so the bar's place along the view, its length and its input stay egui's,
//! and across it too where it takes room beside the content ([`across`] is one over it, whose
//! view is shown with egui's bar as wide as the theme's widest, and which egui then senses where
//! it is drawn alone).

use egui::epaint::{CornerRadiusF32, RectShape};
use egui::layers::ShapeIdx;
use egui::style::{ScrollStyle, StyleModifier};
use egui::{Color32, Context, CornerRadius, Id, Rect, Sense, Shape, Stroke, Ui, Vec2};
use native_theme::{
    Direction, Orientation, PartStated, PartStyle, ResolvedTheme, StyleQuery, WidgetState,
};

use crate::convert::{clamp_length, to_corner_radius};
use crate::fades::Blend as _;
use crate::mapping::{
    edge_shapes, edge_strokes_of, fill_insets_of, fill_of, radius_of, stroke_color_of,
    stroke_width_of,
};
use crate::plugin::window_active;
use crate::{
    FlagFades, Motion, ThemeAtlas, Under, edge_cover, fade, shadow_corners, shadow_shape_on,
};
use across::Across;

/// The home of the handle's transition.
pub(crate) const THUMB_TRANSITION_HOME: &str = "scrollbar.thumb(NONE).transition";

/// The home of the groove's transition.
const TRACK_TRANSITION_HOME: &str = "scrollbar.track(NONE).transition";

/// The home of the groove's fill.
const TRACK_FILL_HOME: &str = "scrollbar.track(NONE).fill";

/// The scroll bars of a view that shows its `ScrollArea` itself, such as `egui_extras`' table:
/// [`Self::begin`] before the view is shown, [`Self::paint`] after it, in the same `Ui`. A view
/// the application shows in a `ScrollArea` of its own takes
/// [`NativeThemeUiExt::native_scroll`](crate::NativeThemeUiExt::native_scroll), which does both.
#[derive(Clone, Copy, Debug)]
#[must_use = "`paint` draws the bars as the theme states them"]
pub struct ScrollBars {
    /// The first shape added after [`Self::begin`].
    first: ShapeIdx,
    /// The one `ScrollArea` whose bars these are; `None` for every one shown since.
    area: Option<Id>,
    /// How far the wheel moved, untaken, at [`Self::begin`].
    wheel: Vec2,
    /// The `Ui`'s scroll style before [`Self::begin`].
    own: ScrollStyle,
}

/// Which view the wheel's last notch moved, per axis: egui spreads a notch over several passes
/// (`WheelState::after_events`).
#[derive(Clone, Copy, Debug, Default)]
struct Notch {
    /// The pass it came in.
    pass: u64,
    taken_by: [Option<Id>; 2],
}

/// One bar egui showed in this pass.
#[derive(Clone, Copy, Debug)]
struct Bar {
    id: Id,
    orientation: Orientation,
    /// The strip egui senses the pointer in: the handle's width across in a bar beside the
    /// content; in one laid over it the whole bar at its widest where the area was shown
    /// (`ScrollStyle::bar_width`), and as it is drawn once [`Self::sensed_in`] has narrowed it.
    strip: Rect,
}

/// The two shapes egui painted a bar with, one after the other: the track, at this place in its
/// layer, and the handle.
struct Painted {
    at: usize,
    track: RectShape,
    handle: RectShape,
}

impl ScrollBars {
    /// Before the view is shown, in the `Ui` it is shown in. Until [`Self::paint`] that `Ui`'s
    /// `spacing.scroll` has a bar laid over the content as wide as the theme's widest, so that
    /// egui takes a press on all of it and the handle stays where it was taken; what the view
    /// holds inherits it, so a `ScrollArea` in it that is shown without this takes the style
    /// from before.
    pub fn begin(ui: &mut Ui) -> Self {
        let first = ui
            .ctx()
            .graphics_mut(|graphics| graphics.entry(ui.layer_id()).next_idx());
        let own = ui.spacing().scroll;
        let width = widest_bar(ui.ctx());
        hold_whole(&mut ui.spacing_mut().scroll, width);
        Self {
            first,
            area: None,
            wheel: ui.input(|i| i.smooth_scroll_delta()),
            own,
        }
    }

    /// `modifier`, the style of a popup that egui lays a `ScrollArea` in itself, as its
    /// `ComboBox` does, with what [`Self::begin`] gives the `Ui` of a view: there `begin` is
    /// called in the area, which has its style by then.
    #[must_use]
    pub fn popup_style(ctx: &Context, modifier: StyleModifier) -> StyleModifier {
        let Some(width) = widest_bar(ctx) else {
            return modifier;
        };
        StyleModifier::new(move |style| {
            modifier.apply(style);
            hold_whole(&mut style.spacing.scroll, Some(width));
        })
    }

    /// Those of the `ScrollArea` `area` (`ScrollAreaOutput::id`) alone.
    pub(crate) fn of(self, area: Id) -> Self {
        Self {
            area: Some(area),
            ..self
        }
    }

    /// After the view is shown: draws its scroll bars as the theme states `scrollbar.track` and
    /// `scrollbar.thumb`, the handle of a view that has the focus or, where `focused` is false or
    /// the window is not active, of one without it (`UNFOCUSED_VIEW`), and answers whether the
    /// pointer went down on one of them in this pass, which on KDE gives the view the focus
    /// ([`press_focuses_view`]). `view` is the view's rectangle
    /// (`ScrollAreaOutput::inner_rect`), in which a move of the pointer shows a bar laid over the
    /// content where the theme says so (`scrollbar.reveal`). With no atlas installed the bars stay
    /// as egui drew them. `ui` has the scroll style from before [`Self::begin`] again.
    pub fn paint(self, ui: &mut Ui, view: Rect, focused: bool) -> bool {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let theme = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
        if theme.is_some_and(|r| r.layout.scroll_chaining == Some(true)) {
            self.keep_notch(ui);
        }
        let mut pressed = false;
        for bar in self.shown(ui) {
            let painted = bar.painted(ui, self.first);
            if self.area.is_none() && painted.is_none() {
                continue;
            }
            let whole = match painted.zip(theme) {
                Some((painted, r)) => bar.rewrite(ui, r, (view, focused), painted),
                None => bar.groove(ui, 1.0),
            };
            pressed |= pressed_on(ui, whole);
        }
        ui.spacing_mut().scroll = self.own;
        pressed
    }

    /// A notch of the wheel that moved this view is used up in it, though it met its end: what
    /// is left of it in later passes goes to no view round this one (kde-more.md K127).
    fn keep_notch(self, ui: &Ui) {
        let id = self.area.unwrap_or(ui.unique_id());
        let pass = ui.ctx().cumulative_pass_nr();
        let (left, new) = ui.input(|i| {
            let wheel = |event: &egui::Event| matches!(event, egui::Event::MouseWheel { .. });
            (i.smooth_scroll_delta(), i.events.iter().any(wheel))
        });
        let store = Id::unique("native_theme_wheel_notch");
        let mut notch: Notch = ui
            .data(|data| data.get_temp(store))
            .filter(|notch: &Notch| !new || notch.pass == pass)
            .unwrap_or(Notch {
                pass,
                ..Default::default()
            });
        let [across, along] = &mut notch.taken_by;
        let mut kept = left;
        for (moved, left, taken_by) in [
            (self.wheel.x, &mut kept.x, across),
            (self.wheel.y, &mut kept.y, along),
        ] {
            if moved == 0.0 {
                continue;
            }
            if *left == 0.0 {
                taken_by.get_or_insert(id);
            } else if *taken_by == Some(id) {
                *left = 0.0;
            }
        }
        if kept != left {
            ui.input_mut(|i| i.smooth_scroll_delta = kept);
        }
        ui.data_mut(|data| data.insert_temp(store, notch));
    }

    /// The bars that may have been shown in this pass.
    fn shown(self, ui: &Ui) -> Vec<Bar> {
        let axes = [
            (0_usize, Orientation::Horizontal),
            (1, Orientation::Vertical),
        ];
        ui.ctx().viewport(|viewport| {
            let widgets = &viewport.this_pass.widgets;
            if let Some(area) = self.area {
                return axes
                    .into_iter()
                    .filter_map(|(axis, orientation)| {
                        // `ScrollArea`'s own id for the bar of an axis (`Prepared::end`)
                        let id = area.with(axis);
                        widgets.get(id).map(|widget| Bar {
                            id,
                            orientation,
                            strip: widget.rect,
                        })
                    })
                    .collect();
            }
            let width = ui.spacing().scroll.bar_width;
            let sense = if ui.is_enabled() {
                Sense::CLICK | Sense::DRAG
            } else {
                Sense::hover()
            };
            widgets
                .get_layer(ui.layer_id())
                .filter(|widget| widget.sense == sense)
                .flat_map(|widget| {
                    let across = [widget.rect.height(), widget.rect.width()];
                    axes.into_iter()
                        .zip(across)
                        .filter(move |(_, across)| (across - width).abs() < 0.01)
                        .map(|((_, orientation), _)| Bar {
                            id: widget.id,
                            orientation,
                            strip: widget.rect,
                        })
                })
                .collect()
        })
    }
}

/// Give the focus to the widget `view` where the pointer goes down on a scroll bar of the
/// `ScrollArea` it is shown in, as on KDE (`docs/todo_v0.8.3_correct-values-facts/kde-more.md`
/// K212): `area` is the area's `ScrollAreaOutput::id`, shown in `ui` by
/// [`NativeThemeUiExt::native_scroll`](crate::NativeThemeUiExt::native_scroll). Call it every
/// pass, after the area: the view keeps the focus through the release, though egui takes it from
/// a widget the pointer is released beside.
pub fn scroll_bar_focuses_view(ui: &Ui, area: Id, view: Id) {
    press_focuses_view(ui, area, view, bar_pressed(ui, area));
}

/// Give the focus to the widget `view` where the pointer went down, in this pass (`pressed`), on a
/// part of the view that takes no focus itself, its scroll bar ([`ScrollBars::paint`]) or a
/// table's header: what [`scroll_bar_focuses_view`] does, for a view that shows its `ScrollArea`
/// itself. Call it every pass, after the view, `key` the view's own.
pub fn press_focuses_view(ui: &Ui, key: Id, view: Id, pressed: bool) {
    let key = key.with("native_theme_view_pressed");
    let since = ui.data(|data| data.get_temp::<bool>(key)) == Some(true);
    if !pressed && !since {
        return;
    }
    if pressed || ui.memory(egui::Memory::focused).is_none() {
        ui.memory_mut(|memory| memory.request_focus(view));
    }
    let down = ui.input(|i| i.pointer.any_down());
    ui.data_mut(|data| data.insert_temp(key, down));
}

/// Whether the pointer went down in this pass on a scroll bar of the `ScrollArea` `area`.
fn bar_pressed(ui: &Ui, area: Id) -> bool {
    let bars = ScrollBars {
        first: ShapeIdx(0),
        area: Some(area),
        wheel: Vec2::ZERO,
        own: ui.spacing().scroll,
    };
    bars.shown(ui)
        .into_iter()
        .any(|bar| pressed_on(ui, bar.groove(ui, 1.0)))
}

/// Whether a button went down in this pass with the pointer over `groove`.
fn pressed_on(ui: &Ui, groove: Rect) -> bool {
    ui.input(|i| i.pointer.any_pressed()) && ui.rect_contains_pointer(groove)
}

/// The distance `thumb`, `scrollbar.thumb` of a bar along `orientation`, states between the
/// handle and the groove's side at the view's edge: its margin on the right of an upright bar, on
/// the left from right to left, and at the bottom of a flat one. `None` where that side is
/// unstated. egui keeps an upright bar at the right from right to left too, where this distance is
/// then from its right edge.
pub(crate) fn edge_margin(
    thumb: &PartStyle,
    orientation: Orientation,
    direction: Direction,
) -> Option<f32> {
    let (side, margin) = if orientation != Orientation::Vertical {
        (PartStated::MARGIN_BOTTOM, thumb.margin.bottom)
    } else if direction == Direction::Rtl {
        (PartStated::MARGIN_LEFT, thumb.margin.left)
    } else {
        (PartStated::MARGIN_RIGHT, thumb.margin.right)
    };
    thumb.stated.contains(side).then_some(margin)
}

/// The width [`ScrollBars::begin`] has egui hold a bar laid over the content in, `None` where no
/// theme states it.
fn widest_bar(ctx: &Context) -> Option<f32> {
    let atlas = ThemeAtlas::from_ctx(ctx);
    let theme = atlas.as_ref().and_then(|atlas| atlas.resolved(ctx));
    theme.and_then(Across::widest)
}

/// Has egui's bar laid over the content `width` wide at the view's edge, at rest too, where one is
/// given: egui senses it in the width it has under the pointer, and takes a press beside the
/// handle it draws as one on the groove, which moves the handle's middle there.
fn hold_whole(scroll: &mut ScrollStyle, width: Option<f32>) {
    if let Some(width) = width.filter(|_| scroll.floating) {
        scroll.bar_width = width;
        scroll.floating_width = width;
        scroll.bar_inner_margin = 0.0;
        scroll.bar_outer_margin = 0.0;
    }
}

impl Bar {
    fn is_vertical(&self) -> bool {
        self.orientation == Orientation::Vertical
    }

    /// `rect`, in the handle's strip across, as wide as the whole groove: the margins egui
    /// keeps on either side of the strip, `share` of them while the bar is coming or going.
    fn grown(&self, ui: &Ui, rect: Rect, share: f32) -> Rect {
        let scroll = ui.spacing().scroll;
        let (inner, outer) = (
            scroll.bar_inner_margin * share,
            scroll.bar_outer_margin * share,
        );
        let mut grown = rect;
        if self.is_vertical() {
            grown.min.x -= inner;
            grown.max.x += outer;
        } else {
            grown.min.y -= inner;
            grown.max.y += outer;
        }
        grown
    }

    /// `groove` no wider than `width` across the bar, about the same middle: the part of it its
    /// fill and line are painted in (`scrollbar.track_painted_width`).
    fn narrowed(&self, groove: Rect, width: f32) -> Rect {
        let mut size = groove.size();
        let across = if self.is_vertical() {
            &mut size.x
        } else {
            &mut size.y
        };
        *across = across.min(width);
        Rect::from_center_size(groove.center(), size)
    }

    /// How far inside the two ends of the view `track` states that the painted groove ends
    /// (`scrollbar.track`'s margin at the ends of the bar): at each 0, the view's end, where none
    /// is stated.
    fn end_margins(&self, track: &PartStyle) -> [f32; 2] {
        let ends = if self.is_vertical() {
            [
                (PartStated::MARGIN_TOP, track.margin.top),
                (PartStated::MARGIN_BOTTOM, track.margin.bottom),
            ]
        } else {
            [
                (PartStated::MARGIN_LEFT, track.margin.left),
                (PartStated::MARGIN_RIGHT, track.margin.right),
            ]
        };
        ends.map(|(side, margin)| {
            if track.stated.contains(side) && margin.is_finite() {
                clamp_length(margin)
            } else {
                0.0
            }
        })
    }

    /// `groove` from `start` after its one end to `end` before the other, no longer than it has
    /// room for.
    fn between(&self, groove: Rect, [start, end]: [f32; 2]) -> Rect {
        let mut inner = groove;
        if self.is_vertical() {
            inner.min.y = (groove.min.y + start).min(groove.max.y);
            inner.max.y = (groove.max.y - end).max(inner.min.y);
        } else {
            inner.min.x = (groove.min.x + start).min(groove.max.x);
            inner.max.x = (groove.max.x - end).max(inner.min.x);
        }
        inner
    }

    /// egui's `handle`, which runs from one end of `track` to the other, laid as far along the
    /// part of it between `ends`, and as much shorter as that is, but no shorter than the style's
    /// least length where that has room.
    fn run_within(&self, ui: &Ui, handle: Rect, track: Rect, ends: [f32; 2]) -> Rect {
        if ends == [0.0; 2] {
            return handle;
        }
        let inner = self.between(track, ends);
        let least = ui.spacing().scroll.handle_min_length;
        let along = |own: [f32; 2], whole: [f32; 2], room: [f32; 2]| {
            let length = |[from, to]: [f32; 2]| to - from;
            let free = length(whole) - length(own);
            let gone = if free > 0.0 {
                ((own[0] - whole[0]) / free).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let share = if length(whole) > 0.0 {
                length(room) / length(whole)
            } else {
                1.0
            };
            let long = (length(own) * share).max(least).min(length(room));
            let from = room[0] + gone * (length(room) - long);
            [from, from + long]
        };
        let mut laid = handle;
        if self.is_vertical() {
            let of = |rect: Rect| [rect.min.y, rect.max.y];
            [laid.min.y, laid.max.y] = along(of(handle), of(track), of(inner));
        } else {
            let of = |rect: Rect| [rect.min.x, rect.max.x];
            [laid.min.x, laid.max.x] = along(of(handle), of(track), of(inner));
        }
        laid
    }

    /// The groove, the whole room the bar takes beside the content; of one over it the strip egui
    /// senses it in.
    fn groove(&self, ui: &Ui, share: f32) -> Rect {
        if ui.spacing().scroll.floating {
            self.strip
        } else {
            self.grown(ui, self.strip, share)
        }
    }

    /// Where the pointer is on a bar over the content drawn in `whole`: there alone, but in the
    /// strip too where that does not hold it all (an area shown in another style than
    /// [`ScrollBars::begin`] gives, or a curve that overshoots), where egui senses the strip.
    fn senses(&self, whole: Rect) -> Rect {
        if self.strip.expand(0.05).contains_rect(whole) {
            whole
        } else {
            whole.union(self.strip)
        }
    }

    /// Has egui sense this bar over the content, from the next pass on, where it is drawn, in
    /// `whole`, and hand what lies under the rest of the strip its presses ([`Self::senses`]).
    fn sensed_in(&self, ui: &Ui, whole: Rect) -> Rect {
        let sensed = self.senses(whole);
        if sensed == whole
            && let Some(mut bar) = ui.ctx().read_response(self.id)
        {
            bar.rect = whole;
            bar.interact_rect = bar.interact_rect.intersect(whole);
            // the same widget once more: its last rectangle holds (`WidgetRects::insert`)
            let _bar = bar.interact(bar.sense);
        }
        sensed
    }

    /// `along` across the bar `width` wide and `outer` from the edge of the view it lies at.
    fn from_edge(&self, ui: &Ui, along: Rect, outer: f32, width: f32) -> Rect {
        let edge = self.grown(ui, self.strip, 1.0).max;
        let mut rect = along;
        if self.is_vertical() {
            rect.max.x = edge.x - outer;
            rect.min.x = rect.max.x - width;
        } else {
            rect.max.y = edge.y - outer;
            rect.min.y = rect.max.y - width;
        }
        rect
    }

    /// The track and the handle `Prepared::end` painted for this bar after `first`: the last two
    /// rectangles of the layer added one after the other, of which the first lies in the strip,
    /// along the whole of it, and holds the second, or is shorter than it.
    fn painted(&self, ui: &Ui, first: ShapeIdx) -> Option<Painted> {
        let near = |a: f32, b: f32| (a - b).abs() < 0.01;
        let spans = |track: Rect| {
            let along = if self.is_vertical() {
                near(track.top(), self.strip.top()) && near(track.bottom(), self.strip.bottom())
            } else {
                near(track.left(), self.strip.left()) && near(track.right(), self.strip.right())
            };
            along && self.strip.expand(0.01).contains_rect(track)
        };
        // in a view shorter than its least length the handle is longer than the bar
        let holds = |track: Rect, handle: Rect| {
            let track = track.expand(0.01);
            if self.is_vertical() {
                track.x_range().contains(handle.left())
                    && track.x_range().contains(handle.right())
                    && (track.contains_rect(handle) || handle.height() > track.height())
            } else {
                track.y_range().contains(handle.top())
                    && track.y_range().contains(handle.bottom())
                    && (track.contains_rect(handle) || handle.width() > track.width())
            }
        };
        ui.ctx().graphics_mut(|graphics| {
            let entries = graphics.entry(ui.layer_id());
            let after = entries.all_entries().skip(first.0.saturating_add(1));
            entries
                .all_entries()
                .skip(first.0)
                .zip(after)
                .enumerate()
                .filter_map(|(n, (track, handle))| match (&track.shape, &handle.shape) {
                    (Shape::Rect(track), Shape::Rect(handle))
                        if spans(track.rect) && holds(track.rect, handle.rect) =>
                    {
                        Some(Painted {
                            at: first.0.saturating_add(n),
                            track: track.clone(),
                            handle: handle.clone(),
                        })
                    }
                    _ => None,
                })
                .last()
        })
    }

    /// The handle's state in this pass, `handle` its rectangle: held, it is pressed and hovered
    /// wherever the pointer is (kde-more.md K206); else the pointer over it, or over the bar
    /// beside it, hovers while no button is down.
    fn state(&self, ui: &Ui, handle: Rect, groove: Rect, focused: bool) -> WidgetState {
        let held = ui
            .ctx()
            .read_response(self.id)
            .is_some_and(|bar| bar.is_pointer_button_down_on() || bar.dragged());
        let mut state = WidgetState::NONE;
        if held {
            state |= WidgetState::PRESSED | WidgetState::HOVER | WidgetState::HOVER_WITHIN;
        } else if !ui.input(|i| i.pointer.any_down()) {
            if ui.rect_contains_pointer(groove) {
                state |= WidgetState::HOVER_WITHIN;
            }
            if ui.rect_contains_pointer(handle) {
                state |= WidgetState::HOVER | WidgetState::HOVER_WITHIN;
            }
        }
        if !focused || !window_active(ui.ctx()) {
            state |= WidgetState::UNFOCUSED_VIEW;
        }
        if !ui.is_enabled() {
            state |= WidgetState::DISABLED;
        }
        state
    }

    /// Puts the theme's track and handle in the place of `painted`, for the view in `view`, with
    /// the focus where `focused`, and answers where the pointer is on the bar.
    fn rewrite(
        &self,
        ui: &Ui,
        r: &ResolvedTheme,
        (view, focused): (Rect, bool),
        painted: Painted,
    ) -> Rect {
        let Painted {
            at,
            track,
            mut handle,
        } = painted;
        let scroll = ui.spacing().scroll;
        let track_part = self.track_part(ui, r);
        // a bar laid over the content: how egui drew its handle, and how the theme lays it across
        let drawn = scroll.floating.then(|| {
            // egui's handle is hovered only where egui senses the bar
            let sensed = ui.ctx().read_response(self.id);
            let hovered = sensed.is_some_and(|bar| bar.hovered());
            let on = if hovered { handle.rect } else { Rect::NOTHING };
            shown_at(ui, self.state(ui, on, self.strip, focused), handle.fill)
        });
        let ends = self.end_margins(&track_part);
        handle.rect = self.run_within(ui, handle.rect, track.rect, ends);
        let over = scroll
            .floating
            .then(|| Across::shown(self, ui, r, handle.rect, focused))
            .flatten();
        let (groove, share) = if let Some((_, across)) = over {
            handle.rect = across.handle_of(self, ui, handle.rect);
            (across.groove_of(self, ui, track.rect), 1.0)
        } else if scroll.floating {
            (track.rect, 1.0)
        } else {
            // egui draws the bar this share of its width while it comes or goes
            let across = if self.is_vertical() {
                track.rect.width()
            } else {
                track.rect.height()
            };
            let share = if scroll.bar_width > 0.0 {
                (across / scroll.bar_width).clamp(0.0, 1.0)
            } else {
                1.0
            };
            (self.grown(ui, track.rect, share), share)
        };
        if !scroll.floating {
            let rest = r.scrollbar.thumb(self.query(WidgetState::NONE));
            let margin = edge_margin(&rest, self.orientation, r.context.direction);
            let by = match margin.filter(|margin| margin.is_finite()) {
                Some(margin) => self.to_margin(groove, handle.rect, clamp_length(margin) * share),
                None => self.beside_lines(groove, &track_part),
            };
            handle.rect = handle.rect.translate(by);
        }
        let (state, near) = match over {
            Some((state, across)) => (state, across.near),
            None if scroll.floating => (self.state(ui, handle.rect, self.strip, focused), 0.0),
            None => (self.state(ui, handle.rect, groove, focused), 0.0),
        };
        // the whole bar, where the pointer is on it
        let whole_bar = if over.is_some() {
            self.sensed_in(ui, groove)
        } else {
            self.groove(ui, 1.0)
        };
        let revealed = if scroll.floating {
            reveal::share(ui, r, self, (view, whole_bar, handle.rect), state)
        } else {
            None
        };
        let opacity = if let Some(drawn) = drawn {
            let Some(egui_s) = drawn else {
                // a handle of no colour: how much of the bar shows is not known, and none does
                ui.ctx().graphics_mut(|graphics| {
                    let list = graphics.entry(ui.layer_id());
                    list.mutate_shape(ShapeIdx(at), |entry| entry.shape = Shape::Noop);
                });
                return whole_bar;
            };
            // a bar the theme shows has at least egui's opacity of one shown, away from the
            // pointer too, and one under the pointer egui's of such a one, which egui fades in
            // over a time of its own
            let whole = ui.painter().opacity();
            let pointed = near * scroll.interact_handle_opacity * whole;
            let least = pointed.max(scroll.active_handle_opacity * whole);
            revealed.map_or(egui_s.max(pointed), |share| share * egui_s.max(least))
        } else {
            ui.painter().opacity()
        };
        let (fill, line) = self.look(ui, r, state);
        let part = r.scrollbar.thumb(self.query(state));
        let corners = radius_of(&part).map_or(handle.corner_radius, |radius| {
            to_corner_radius(handle.corner_radius, radius)
        });
        let faded = |color: Color32| color.gamma_multiply(opacity);
        let fill = fill.map_or(handle.fill, faded);
        let line = Stroke::new(line.width, faded(line.color));
        let place = (handle.rect, corners);
        let layers = |inset| layers_shape(ui, place, (fill, line), (&part, inset), opacity);
        let mut shapes = Vec::from_iter(layers(false));
        match box_shape(ui.painter(), place, fill, line, &part) {
            Shape::Vec(own) => shapes.extend(own),
            own => shapes.push(own),
        }
        shapes.extend(layers(true));
        let new_handle = Shape::Vec(shapes);
        let groove = self.between(groove, ends);
        let width = r.scrollbar.track_painted_width.filter(|w| w.is_finite());
        let new_track: Shape = if scroll.floating {
            let rect = width.map_or(groove, |width| self.narrowed(groove, width));
            let fill = if let Some(fill) = self.groove_fill(ui, r, state, near) {
                faded(fill)
            } else {
                // egui's own groove, as wide as the bar is now, hidden with it
                let pointed = near * scroll.interact_background_opacity * ui.painter().opacity();
                let pointed = ui.visuals().extreme_bg_color.gamma_multiply(pointed);
                let shown = if pointed.a() > track.fill.a() {
                    pointed
                } else {
                    track.fill
                };
                match revealed {
                    Some(share) => shown.gamma_multiply(share),
                    None => shown,
                }
            };
            let corners = radius_of(&r.scrollbar.track(self.query(state)))
                .map_or(track.corner_radius, |radius| {
                    to_corner_radius(track.corner_radius, radius)
                });
            RectShape {
                rect,
                fill,
                corner_radius: corners,
                ..track
            }
            .into()
        } else {
            let painted = width.map_or(groove, |width| self.narrowed(groove, width * share));
            groove_shape(ui.painter(), (&track, painted), &track_part, opacity)
        };
        ui.ctx().graphics_mut(|graphics| {
            let list = graphics.entry(ui.layer_id());
            list.mutate_shape(ShapeIdx(at), |entry| entry.shape = new_track);
            list.mutate_shape(ShapeIdx(at.saturating_add(1)), |entry| {
                entry.shape = new_handle;
            });
        });
        whole_bar
    }

    /// The fill of a groove over the content at `state`, `None` where the theme states none: on
    /// its way by the groove's own transition, or, where it states none, as far between its fill
    /// away from the pointer and under it as `near` is, as the bar widens.
    fn groove_fill(
        &self,
        ui: &Ui,
        r: &ResolvedTheme,
        state: WidgetState,
        near: f32,
    ) -> Option<Color32> {
        let of = |state| {
            let part = r.scrollbar.track(self.query(state));
            fill_of(&part, TRACK_FILL_HOME).ok().flatten()
        };
        if let Some(transition) = r.scrollbar.track(self.query(state)).transition {
            let motion = Motion::of(r, Some(transition), TRACK_TRANSITION_HOME);
            let id = self.id.with("native_theme_scroll_groove");
            return Some(fade(ui.ctx(), id, of(state)?, motion.ok().flatten()));
        }
        let pointed = WidgetState::HOVER | WidgetState::HOVER_WITHIN | WidgetState::PRESSED;
        let away = state.difference(pointed);
        let on = if state.contains(WidgetState::HOVER_WITHIN) {
            state
        } else {
            away | WidgetState::HOVER_WITHIN
        };
        Some(of(away)?.part_way(&of(on)?, near))
    }

    fn query(&self, state: WidgetState) -> StyleQuery {
        StyleQuery::new(state).orientation(self.orientation)
    }

    /// `scrollbar.track`. From right to left egui's vertical bar stays at the right of the
    /// content, so a line the theme states on its content's side, then the right, is on the
    /// left.
    fn track_part(&self, ui: &Ui, r: &ResolvedTheme) -> PartStyle {
        let state = if ui.is_enabled() {
            WidgetState::NONE
        } else {
            WidgetState::DISABLED
        };
        let mut part = r.scrollbar.track(self.query(state));
        if self.is_vertical() && r.context.direction == Direction::Rtl {
            part.stroke = mirrored(&part.stroke);
        }
        part
    }

    /// How far `handle` stands from where it is `margin` from the side of `groove` at the view's
    /// edge, or as far from it as the groove has room for.
    fn to_margin(&self, groove: Rect, handle: Rect, margin: f32) -> Vec2 {
        let (groove_ends, handle_ends, free) = (
            groove.max,
            handle.max,
            (groove.size() - handle.size()).max(Vec2::ZERO),
        );
        if self.is_vertical() {
            Vec2::new(groove_ends.x - margin.min(free.x) - handle_ends.x, 0.0)
        } else {
            Vec2::new(0.0, groove_ends.y - margin.min(free.y) - handle_ends.y)
        }
    }

    /// How far the handle stands from the middle of the `groove`, where egui puts it: it is in
    /// the middle of what the lines of `track` leave of it (kde-more.md K172: 7 of the 21 px
    /// before the 8 px handle and 6 after it, beside a line of 1 px).
    fn beside_lines(&self, groove: Rect, track: &PartStyle) -> Vec2 {
        let [top, right, bottom, left] = edge_strokes_of(track);
        let mut free = groove;
        if self.is_vertical() {
            if let Some(line) = left {
                free.min.x += line.width;
            }
            if let Some(line) = right {
                free.max.x -= line.width;
            }
        } else {
            if let Some(line) = top {
                free.min.y += line.width;
            }
            if let Some(line) = bottom {
                free.max.y -= line.width;
            }
        }
        let (middle, own) = (free.center(), groove.center());
        Vec2::new(middle.x - own.x, middle.y - own.y)
    }

    /// The handle's fill, `None` where the theme states none, and its line at `state`: on their
    /// way by the fades the part states (kde-more.md K199), else by its transition, a press at
    /// once.
    fn look(&self, ui: &Ui, r: &ResolvedTheme, state: WidgetState) -> (Option<Color32>, Stroke) {
        let of = |state| {
            let part = r.scrollbar.thumb(self.query(state));
            let fill = fill_of(&part, "scrollbar.thumb(NONE).fill").ok().flatten();
            let line = stroke_width_of(&part)
                .zip(stroke_color_of(&part))
                .map_or(Stroke::NONE, |(width, color)| Stroke::new(width, color));
            (fill, line)
        };
        let id = self.id.with("native_theme_scroll_bar");
        let rest = r.scrollbar.thumb(self.query(WidgetState::NONE));
        if let Some(fades) = rest.stated_fades() {
            let fades = FlagFades::of(ui.ctx(), (id, None), r, fades, state);
            let fill = fades.color(PartStated::FILL, |state| of(state).0);
            let states = fades.thumb_line_states(r.scrollbar.idle_line_weight);
            let line = FlagFades::<PartStated>::mix_lines(&states, |state| Some(of(state).1));
            return (fill, line.unwrap_or(Stroke::NONE));
        }
        let now = r.scrollbar.thumb(self.query(state));
        let motion = Motion::of(r, now.transition, THUMB_TRANSITION_HOME)
            .ok()
            .flatten()
            .filter(|_| !state.contains(WidgetState::PRESSED));
        let (fill, line) = of(state);
        let Some(fill) = fill else {
            return (None, line);
        };
        let (fill, line) = fade(ui.ctx(), id, (fill, line), motion);
        (Some(fill), line)
    }
}

/// The opacity egui painted a floating handle at, `drawn` the colour it painted: its alpha's
/// share of that of the colour it takes at `state`. `None` where that is transparent, so that
/// nothing is known of it.
fn shown_at(ui: &Ui, state: WidgetState, drawn: Color32) -> Option<f32> {
    let widgets = &ui.visuals().widgets;
    let whole = if state.contains(WidgetState::PRESSED) {
        widgets.active.bg_fill
    } else if state.contains(WidgetState::HOVER) {
        widgets.hovered.bg_fill
    } else {
        widgets.inactive.bg_fill
    };
    (whole.a() > 0).then(|| (f32::from(drawn.a()) / f32::from(whole.a())).min(1.0))
}

/// The whole `groove` in the fill `part` states, else in that of the track egui drew, the stated
/// lines over it; nothing where it has no width.
fn groove_shape(
    painter: &egui::Painter,
    (own, groove): (&RectShape, Rect),
    part: &PartStyle,
    opacity: f32,
) -> Shape {
    if !groove.is_positive() {
        return Shape::Noop;
    }
    let stated = fill_of(part, "scrollbar.track(NONE).fill").ok().flatten();
    let fill = stated.map_or(own.fill, |fill| fill.gamma_multiply(opacity));
    let corners = radius_of(part).map_or(own.corner_radius, |radius| {
        to_corner_radius(own.corner_radius, radius)
    });
    let mut shapes = vec![Shape::rect_filled(groove, corners, fill)];
    let at = (
        painter.pixels_per_point(),
        crate::mapping::installed_raster(painter.ctx()),
    );
    for mut line in edge_shapes(groove, part, at) {
        egui::epaint::shape_transform::adjust_colors(&mut line, move |color| {
            *color = color.gamma_multiply(opacity);
        });
        shapes.push(line);
    }
    Shape::Vec(shapes)
}

/// `fill` and over it `line` in one shape: the line inside the edge of `rect`, the fill ending
/// under it where `part` says ([`fill_insets_of`]), its corners' radii less by as much; a line
/// narrower than a device pixel at its width, which the install plugin lays as Qt's thin line
/// drawer does ([`crate::pixels::thin_strokes`]).
fn box_shape(
    painter: &egui::Painter,
    (rect, corners): (Rect, CornerRadius),
    fill: Color32,
    line: Stroke,
    part: &PartStyle,
) -> Shape {
    use egui::emath::GuiRounding as _;
    let pixels_per_point = painter.pixels_per_point();
    let rect = rect.round_to_pixels(pixels_per_point);
    if let Some(shape) = path_shape(painter, (rect, corners), fill, line, part) {
        return shape;
    }
    // epaint rounds a corner by half the shorter side at most, the fill's by what is left of it
    let most = 0.5 * rect.width().min(rect.height());
    let [inset, ..] = fill_insets_of(part);
    let corner = |radius: u8| {
        let radius = f32::from(radius).min(most) - inset;
        radius.max(0.0).round() as u8
    };
    let inner = CornerRadius {
        nw: corner(corners.nw),
        ne: corner(corners.ne),
        sw: corner(corners.sw),
        se: corner(corners.se),
    };
    let mut shapes = vec![
        RectShape::filled(rect.shrink(inset), inner, fill)
            .with_round_to_pixels(false)
            .into(),
    ];
    if !line.is_empty() {
        shapes.push(Shape::rect_stroke(
            rect,
            corners,
            line,
            egui::StrokeKind::Inside,
        ));
    }
    Shape::Vec(shapes)
}

/// The layers of `part`'s shadows round the box [`box_shape`] draws in `rect` in `fill` and
/// `line`: those outside it, which lie under it, or, where `inset`, those inside, which lie over
/// it, at `opacity` as the box is; `None` where `part` states none.
fn layers_shape(
    ui: &Ui,
    (rect, corners): (Rect, CornerRadius),
    (fill, line): (Color32, Stroke),
    (part, inset): (&PartStyle, bool),
    opacity: f32,
) -> Option<Shape> {
    use egui::emath::GuiRounding as _;
    if !part.stated.contains(PartStated::SHADOWS) || opacity <= 0.0 {
        return None;
    }
    let layers = part.shadows.as_deref()?;
    let pixels_per_point = ui.pixels_per_point();
    let feather = ui.ctx().tessellation_options(|options| {
        if options.feathering {
            options.feathering_size_in_pixels
        } else {
            0.0
        }
    });
    let [fill_end, ..] = fill_insets_of(part);
    let under = Under {
        pixels_per_point,
        feather,
        cover: edge_cover(fill, fill_end, line, pixels_per_point),
        clip: ui.clip_rect(),
    };
    let rect = rect.round_to_pixels(pixels_per_point);
    let corners = shadow_corners(corners, part);
    let mut shape = shadow_shape_on(rect, corners, layers, inset, under);
    if matches!(shape, Shape::Noop) {
        return None;
    }
    egui::epaint::shape_transform::adjust_colors(&mut shape, move |color| {
        *color = color.gamma_multiply(opacity);
    });
    Some(shape)
}

/// [`box_shape`] on the path Qt draws the box on ([`crate::pixels::rounded_box`]): the line
/// centred on the path `part`'s stroke inset inside `rect` (half the line's width where none is
/// stated), the fill ending where [`fill_insets_of`] ends it, moved by as much as that inset
/// differs from half the line's width, every corner `part` states (else `corners`) cut to half
/// the path's side on each axis where the theme states `layout.raster_rule` `QtRaster`, else to
/// half its shorter side as epaint cuts ([`crate::pixels::epaint_cut`]). `None` where `part`
/// states its corners in a way this does not
/// read (concentric), or the path cannot be laid.
fn path_shape(
    painter: &egui::Painter,
    (rect, corners): (Rect, CornerRadius),
    fill: Color32,
    line: Stroke,
    part: &PartStyle,
) -> Option<Shape> {
    use crate::pixels::{epaint_cut, rounded_box};
    let radii = radii_of(part, corners)?;
    // an over-long radius is cut per axis only where the theme states Qt's raster
    let qt =
        crate::mapping::installed_raster(painter.ctx()) == Some(native_theme::RasterRule::QtRaster);
    let radii = if qt { radii } else { epaint_cut(rect, radii) };
    let tolerance = painter.ctx().tessellation_options(|o| o.bezier_tolerance);
    let half = 0.5 * line.width;
    let inset = part.stroke_inset.filter(|v| v.is_finite()).unwrap_or(half);
    let [under, ..] = fill_insets_of(part);
    let fill_end = if under > 0.0 {
        under + inset - half
    } else {
        0.0
    };
    let mut shapes = vec![Shape::convex_polygon(
        rounded_box(rect, radii, fill_end, tolerance)?,
        fill,
        Stroke::NONE,
    )];
    if !line.is_empty() {
        // a thin line along the box path's own cubics, as Qt's thin drawer lays it; else the
        // line along the points egui flattened the curves to
        let drawn = match crate::pixels::qt_box_line(painter, (rect, radii), inset, line) {
            Some(mesh) => mesh,
            None => Shape::closed_line(rounded_box(rect, radii, inset, tolerance)?, line),
        };
        shapes.push(drawn);
    }
    Some(Shape::Vec(shapes))
}

/// The radii of `part`'s outline where it states them, else `corners`'; a pill's `u8::MAX`,
/// which [`crate::pixels::rounded_box`] takes as half the shorter side. `None` for a concentric
/// radius, which needs the container's.
fn radii_of(part: &PartStyle, corners: CornerRadius) -> Option<CornerRadiusF32> {
    use native_theme::CornerRadius as Stated;
    if !part.stated.contains(PartStated::CORNERS) {
        return Some(corners.into());
    }
    match part.corners.radius {
        Stated::None => Some(CornerRadiusF32::ZERO),
        Stated::Uniform(r) => Some(CornerRadiusF32::same(r)),
        Stated::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        } => Some(CornerRadiusF32 {
            nw: top_left,
            ne: top_right,
            se: bottom_right,
            sw: bottom_left,
        }),
        Stated::Pill => Some(CornerRadiusF32::same(f32::from(u8::MAX))),
        _ => None,
    }
}

/// `stroke` with its left and right sides swapped.
fn mirrored(stroke: &native_theme::Stroke) -> native_theme::Stroke {
    match stroke {
        native_theme::Stroke::Complex(sides) => native_theme::Stroke::sides(
            sides.top.clone(),
            sides.left.clone(),
            sides.bottom.clone(),
            sides.right.clone(),
            sides.align,
        ),
        other => other.clone(),
    }
}

mod across;
mod reveal;

#[cfg(test)]
mod tests;
