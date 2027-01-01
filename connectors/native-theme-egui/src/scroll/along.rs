//! Where a bar's groove and its handle lie along the view: the groove ends `scrollbar.track`'s
//! margin inside the view's ends, the handle runs `scrollbar.track`'s padding inside the groove's,
//! and is drawn `scrollbar.thumb`'s margin shorter at each of its own, which a press is on all the
//! same. egui draws, senses and drags a handle in one range, `ScrollArea::scroll_bar_rect`'s, the
//! view's where none is given: [`show`] gives the area the one the handle runs in, from the view the
//! last pass showed, and a bar that egui ran in another is drawn in it ([`Lane::handle`]).

use egui::scroll_area::{ScrollAreaOutput, State};
use egui::{Id, Rangef, Rect, ScrollArea, Sense, Ui, Vec2};
use native_theme::{
    Edges, Orientation, PartStated, PartStyle, ResolvedTheme, StyleQuery, WidgetState,
};

use super::{Bar, ScrollBars};
use crate::ThemeAtlas;
use crate::convert::clamp_length;

/// The two ways a bar lies, in egui's order of them.
const WAYS: [Orientation; 2] = [Orientation::Horizontal, Orientation::Vertical];

/// How far apart two places along a bar are the same, in points: what the reckoning of one from
/// another leaves of an `f32` on a screen.
pub(super) const PLACE: f32 = 1e-3;

/// What the theme states at the two ends of a bar, its start first; 0 where it states nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ends {
    /// From the view's end to the groove's.
    groove: [f32; 2],
    /// From the groove's end to where the handle goes no farther.
    run: [f32; 2],
    /// From the handle's end to where it is drawn to.
    pub(super) handle: [f32; 2],
}

/// A bar along its view.
#[derive(Clone, Copy, Debug)]
pub(super) struct Lane {
    /// The groove that is painted.
    pub(super) groove: Rangef,
    /// What the handle runs in.
    pub(super) run: Rangef,
    /// Where the pointer is on the bar.
    pub(super) reach: Rangef,
}

/// `range` from `start` after its one end to `end` before the other, no longer than it has room
/// for.
pub(super) fn within(range: Rangef, [start, end]: [f32; 2]) -> Rangef {
    let min = (range.min + start).min(range.max);
    Rangef::new(min, (range.max - end).max(min))
}

fn same(a: Rangef, b: Rangef) -> bool {
    (a.min - b.min).abs() < PLACE && (a.max - b.max).abs() < PLACE
}

/// `edges` of `part` at the ends of a bar along `orientation`, `sides` its flags for the top, the
/// bottom, the left and the right.
fn at_ends(
    part: &PartStyle,
    orientation: Orientation,
    edges: &Edges,
    [top, bottom, left, right]: [PartStated; 4],
) -> [f32; 2] {
    let ends = if orientation == Orientation::Vertical {
        [(top, edges.top), (bottom, edges.bottom)]
    } else {
        [(left, edges.left), (right, edges.right)]
    };
    ends.map(|(side, length)| {
        if part.stated.contains(side) && length.is_finite() {
            clamp_length(length)
        } else {
            0.0
        }
    })
}

impl Ends {
    /// Those of a bar along `orientation`, `enabled` or not: one length in every state the pointer
    /// brings, so that the handle stays under it.
    pub(super) fn of(r: &ResolvedTheme, orientation: Orientation, enabled: bool) -> Self {
        let state = if enabled {
            WidgetState::NONE
        } else {
            WidgetState::DISABLED
        };
        let query = StyleQuery::new(state).orientation(orientation);
        let (track, thumb) = (r.scrollbar.track(query), r.scrollbar.thumb(query));
        let margin = |part: &PartStyle| {
            let sides = [
                PartStated::MARGIN_TOP,
                PartStated::MARGIN_BOTTOM,
                PartStated::MARGIN_LEFT,
                PartStated::MARGIN_RIGHT,
            ];
            at_ends(part, orientation, &part.margin, sides)
        };
        let padding = [
            PartStated::PADDING_TOP,
            PartStated::PADDING_BOTTOM,
            PartStated::PADDING_LEFT,
            PartStated::PADDING_RIGHT,
        ];
        Self {
            groove: margin(&track),
            run: at_ends(&track, orientation, &track.padding, padding),
            handle: margin(&thumb),
        }
    }

    /// What a bar's handle runs in where the bar has `whole`.
    fn run(&self, whole: Rangef) -> Rangef {
        within(within(whole, self.groove), self.run)
    }

    /// The range egui is given for a bar of a view that is `whole` long: the handle's, or, where
    /// that is no longer than the handle is at `least`, the view's, as egui's handle would go
    /// backwards in it.
    fn given(&self, whole: Rangef, least: f32) -> Rangef {
        let run = self.run(whole);
        if run.span() > least { run } else { whole }
    }
}

impl Lane {
    /// `bar` of the view `view` with the theme's `ends`.
    pub(super) fn of(bar: &Bar, view: Rect, ends: &Ends) -> Self {
        let whole = bar.whole(view);
        let groove = within(whole, ends.groove);
        Self {
            groove,
            run: ends.run(whole),
            reach: if bar.given { groove } else { whole },
        }
    }

    /// egui's handle `own`, which runs from one end of `track` to the other, laid as far along the
    /// range the handle runs in, and as much shorter as that is, but no shorter than `least` where
    /// that has room; `own` itself where egui ran it there.
    pub(super) fn handle(&self, own: Rangef, track: Rangef, least: f32) -> Rangef {
        let (run, whole, long) = (self.run, track.span(), own.span());
        if same(track, run) && long + PLACE >= least && long <= run.span() + PLACE {
            return own;
        }
        let free = whole - long;
        let gone = if free > 0.0 {
            ((own.min - track.min) / free).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let share = if whole > 0.0 { run.span() / whole } else { 1.0 };
        let long = (long * share).max(least).min(run.span());
        let from = run.min + gone * (run.span() - long);
        Rangef::new(from, from + long)
    }
}

impl Bar {
    /// Whether the handle, `least` long at least, is as long as what it runs in, the bar being of
    /// the view `view`.
    fn has_no_way(&self, ui: &Ui, view: Rect, least: f32) -> bool {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
        r.is_some_and(|r| {
            let ends = Ends::of(r, self.orientation, ui.is_enabled());
            ends.run(self.whole(view)).span() <= least
        })
    }

    /// `rect` along the bar.
    pub(super) fn along(&self, rect: Rect) -> Rangef {
        if self.is_vertical() {
            rect.y_range()
        } else {
            rect.x_range()
        }
    }

    /// `rect` with `along` for its range along the bar.
    pub(super) fn laid(&self, rect: Rect, along: Rangef) -> Rect {
        if self.is_vertical() {
            Rect::from_x_y_ranges(rect.x_range(), along)
        } else {
            Rect::from_x_y_ranges(along, rect.y_range())
        }
    }

    /// The range of `view` the bar is shown along: all of it where [`show`] gave egui the bar's,
    /// else the one egui ran it in, the application's where that gave one.
    fn whole(&self, view: Rect) -> Rangef {
        self.along(if self.given { view } else { self.strip })
    }

    /// Takes the pointer where the bar, drawn in `whole`, goes on past the range egui was given,
    /// so that a press there is not one on what lies under it.
    pub(super) fn cover_ends(&self, ui: &Ui, whole: Rect) {
        if !self.given {
            return;
        }
        let Some(sense) = ui.ctx().read_response(self.id).map(|bar| bar.sense) else {
            return;
        };
        let (drawn, own) = (self.along(whole), self.along(self.strip));
        let ends = [
            Rangef::new(drawn.min, own.min),
            Rangef::new(own.max, drawn.max),
        ];
        for (end, id) in ends.into_iter().zip(self.end_ids()) {
            if end.span() > PLACE {
                let _end = ui.interact(self.laid(whole, end), id, sense);
            }
        }
    }

    fn end_ids(&self) -> [Id; 2] {
        [0, 1].map(|end: u8| self.id.with(("native_theme_scroll_end", end)))
    }

    /// Whether the pointer is on one of the ends [`Self::cover_ends`] took it at in this pass.
    pub(super) fn on_an_end(&self, ui: &Ui) -> bool {
        let rects = ui.ctx().viewport(|viewport| {
            let widgets = &viewport.this_pass.widgets;
            self.end_ids()
                .map(|id| widgets.get(id).map(|widget| widget.rect))
        });
        rects
            .into_iter()
            .flatten()
            .any(|rect| ui.rect_contains_pointer(rect))
    }
}

/// What a pass of [`show`] leaves for the next one.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Seen {
    area: Id,
    /// The view's size.
    view: Vec2,
    /// Whether egui lays the area's bars along the view, as it does unless the application gave
    /// them a rectangle of its own; false while none has been shown.
    along_view: bool,
    /// Which of the two bars, the flat one first, is shown with no way for its handle to go.
    no_way: [bool; 2],
}

/// The rectangle egui is to run the bars of the view `view` in, `None` for the view's own; where
/// the theme states nothing at the bars' ends, that is always so.
fn given(ui: &Ui, view: Rect, least: f32) -> Option<Rect> {
    let atlas = ThemeAtlas::from_ctx(ui.ctx())?;
    let r = atlas.resolved(ui.ctx())?;
    let [flat, upright] = WAYS.map(|way| Ends::of(r, way, ui.is_enabled()));
    let rect = Rect::from_x_y_ranges(
        flat.given(view.x_range(), least),
        upright.given(view.y_range(), least),
    );
    (rect != view).then_some(rect)
}

/// Shows `add_contents` in `area` with the theme's bars
/// ([`NativeThemeUiExt::native_scroll`](crate::NativeThemeUiExt::native_scroll)), egui running
/// their handles where they are drawn: from the second pass on, and from the next one after the
/// view has another size, which is asked for then; until it comes the bars are drawn there from
/// where egui ran them. A handle with no way to go, as long as what it runs in, leaves the view
/// where it is, whatever takes hold of it.
pub(crate) fn show<R>(
    ui: &mut Ui,
    mut area: ScrollArea,
    focused: bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> ScrollAreaOutput<R> {
    let key = ui.unique_id().with("native_theme_scroll_along");
    let last = ui.data(|data| data.get_temp::<Seen>(key));
    let bars = ScrollBars::begin(ui);
    let least = ui.spacing().scroll.handle_min_length;
    // where egui will lay the view (`ScrollArea::begin`)
    let start = ui.available_rect_before_wrap().min;
    let view = last.map(|seen| Rect::from_min_size(start, seen.view));
    let run = view
        .filter(|_| last.is_some_and(|seen| seen.along_view))
        .and_then(|view| given(ui, view, least));
    if let Some(run) = run {
        area = area.scroll_bar_rect(run);
    }
    let before = last.and_then(|seen| State::load(ui.ctx(), seen.area));
    if let Some((seen, view)) = last.zip(view) {
        // a handle longer than egui's bar would leave it no place to put it in (`f32::clamp`)
        let laid = run.unwrap_or(view);
        let shortest = [laid.width(), laid.height()]
            .into_iter()
            .zip(seen.no_way)
            .filter_map(|(long, none)| none.then_some(long))
            .fold(f32::INFINITY, f32::min);
        if shortest <= least {
            ui.spacing_mut().scroll.handle_min_length = 0.5 * shortest.max(0.0);
        }
    }

    let mut out = area.show(ui, add_contents);
    ui.spacing_mut().scroll.handle_min_length = least;
    let bars = ScrollBars {
        given: run.is_some(),
        ..bars.of(out.id)
    };

    let same_area = last.filter(|seen| seen.area == out.id);
    let shown = bars.shown(ui);
    let along_view = match same_area {
        Some(seen) if run.is_some() || shown.is_empty() => seen.along_view,
        _ => {
            let along = |bar: &Bar| same(bar.along(bar.strip), bar.along(out.inner_rect));
            run.is_none() && !shown.is_empty() && shown.iter().all(along)
        }
    };
    let stuck: Vec<Bar> = shown
        .iter()
        .copied()
        .filter(|bar| bar.has_no_way(ui, out.inner_rect, least))
        .collect();
    let no_way = WAYS.map(|way| stuck.iter().any(|bar| bar.orientation == way));
    let held = stuck.iter().any(|bar| {
        let response = ui.ctx().read_response(bar.id);
        response.is_some_and(|bar| bar.interact_pointer_pos().is_some())
    });
    if let Some(before) = before.filter(|_| held && same_area.is_some()) {
        before.store(ui.ctx(), out.id);
        out.state = before;
    }
    bars.paint(ui, out.inner_rect, focused);

    let seen = Seen {
        area: out.id,
        view: out.inner_rect.size(),
        along_view,
        no_way,
    };
    if last != Some(seen) {
        ui.data_mut(|data| data.insert_temp(key, seen));
        let next = given(ui, out.inner_rect, least).filter(|_| along_view);
        if !shown.is_empty() && next != run {
            ui.ctx().request_repaint();
        }
    }
    out
}
