//! [`Parts`]: where a widget of this crate painted its parts.

use std::borrow::Cow;

use native_theme_egui::egui;
use native_theme_egui::egui::util::id_type_map::RawKey;

/// The rectangles a widget of this crate painted its named parts in, in the coordinates of the
/// `Ui` it was added to, as the pass that drew it last painted them: what a test or a layout
/// inspector reads to find a switch's thumb or a slider's fill without re-deriving the widget's
/// geometry.
///
/// | widget | parts |
/// |---|---|
/// | [`Switch`](crate::switch::Switch) | `track`, `thumb`, `label` (when labelled) |
/// | [`Slider`](crate::slider::Slider) | `track`, `fill`, `thumb` |
/// | [`RangeSlider`](crate::slider::RangeSlider) | `track`, `fill`, `thumb_low`, `thumb_high` |
/// | [`RadioButton`](crate::radio_button::RadioButton) | `indicator`, `dot` (when checked), `label` |
/// | [`CheckBox`](crate::check_box::CheckBox) | `indicator`, `mark` (when checked or half checked: the theme's mark's square, else egui's mark's), `label` |
/// | [`ProgressBar`](crate::progress_bar::ProgressBar) | `fill` |
/// | [`SegmentedControl`](crate::segmented_control::SegmentedControl) | `segment_<n>` from 0, `divider_<n>` between segment `n` and the next in its row (none where the theme states `segmented_control.segment_gap` and a segment's padding on every side, which makes each a box of its own) |
/// | [`Expander`](crate::expander::Expander) | `header`, `arrow`, `title`, `body` (when open), `frame` (when `frame_enabled` draws one) |
/// | [`ComboBox`](crate::combo_box::ComboBox) | `text`, `arrow` |
/// | [`SpinBox`](crate::spin_box::SpinBox) | `text`, `arrows` |
///
/// A widget drawn with egui's own counterpart, where no atlas is installed or a size is not
/// finite, records none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parts(Vec<(Cow<'static, str>, egui::Rect)>);

impl Parts {
    /// The parts the widget answering with `response` painted in the pass that drew it, in
    /// whichever viewport drew it; `None` for a response no widget of this crate recorded parts
    /// for, and for one not drawn in the last two passes of its viewport that drew a widget of
    /// this crate.
    pub fn of(response: &egui::Response) -> Option<Self> {
        Self::of_id(&response.ctx, response.id)
    }

    /// [`Parts::of`] the widget answering with `id`, read before it answers: what a widget
    /// reads of the last pass that drew it.
    pub(crate) fn of_id(ctx: &egui::Context, id: egui::Id) -> Option<Self> {
        let viewport = ctx.viewport_id();
        ctx.data(|d| {
            // Borrowed, not cloned as `get_temp` clones (`egui/src/util/id_type_map.rs:448-450`).
            let store = d
                .get_temp_raw(RawKey::new::<PartsStore>(store_key()))?
                .downcast_ref::<PartsStore>()?;
            // The viewport being drawn first; the others' ids are their own, as each viewport's
            // root `Ui` is salted with its id (`egui/src/context.rs:802`).
            let others = store.0.iter().filter(|(v, _)| **v != viewport);
            store
                .0
                .get(&viewport)
                .into_iter()
                .chain(others.map(|(_, generations)| generations))
                .find_map(|generations| generations.get(id))
                .cloned()
        })
    }

    /// The part named `name`, where the widget painted one.
    pub fn get(&self, name: &str) -> Option<egui::Rect> {
        self.0
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, rect)| *rect)
    }

    /// Every part, in the order the widget painted them.
    pub fn iter(&self) -> impl Iterator<Item = (&str, egui::Rect)> + '_ {
        self.0.iter().map(|(n, rect)| (n.as_ref(), *rect))
    }

    /// Add the part `name` at `rect`.
    pub(crate) fn push(&mut self, name: impl Into<Cow<'static, str>>, rect: egui::Rect) {
        self.0.push((name.into(), rect));
    }

    /// Every part moved to its mirror place in `within` ([`mirrored`]).
    pub(crate) fn mirror(&mut self, within: egui::Rect) {
        for (_, rect) in &mut self.0 {
            *rect = mirrored(*rect, within);
        }
    }

    /// Keep these as the parts of the widget answering with `id` in this pass, for
    /// [`Parts::of`].
    pub(crate) fn store(self, ctx: &egui::Context, id: egui::Id) {
        // Outside the accessor: each takes the `Context` lock itself.
        let (viewport, pass) = (ctx.viewport_id(), ctx.cumulative_pass_nr());
        let root_pass = ctx.cumulative_pass_nr_for(egui::ViewportId::ROOT);
        let others = ctx.data_mut(|d| {
            let store = d.get_temp_mut_or_default::<PartsStore>(store_key());
            let generations = store.0.entry(viewport).or_default();
            let first = generations.current.pass != pass;
            if first {
                std::mem::swap(&mut generations.current, &mut generations.previous);
                generations.current.pass = pass;
                generations.current.parts.clear();
            }
            generations.current.root_pass = root_pass;
            generations.current.parts.insert(id, self);
            // On the pass's first record, the other viewports whose parts are kept, but for
            // those written since the root last completed a pass.
            first.then(|| {
                store
                    .0
                    .iter()
                    .filter(|&(&v, g)| {
                        v != viewport
                            && v != egui::ViewportId::ROOT
                            && g.current.root_pass != root_pass
                    })
                    .map(|(&v, _)| v)
                    .collect::<Vec<_>>()
            })
        });
        if let Some(others) = others.filter(|others| !others.is_empty()) {
            forget_closed_viewports(ctx, others);
        }
    }
}

/// Drop the parts of the viewports of `others` that egui no longer has, as egui drops its own
/// state of a closed viewport (`egui/src/context.rs:2756-2790`, `:2829-2835`).
///
/// egui counts a viewport it has no longer as having completed no pass
/// (`Context::cumulative_pass_nr_for`, `egui-0.38.0/src/context.rs:2114-2120`). A viewport
/// that kept parts has begun a pass, so one still open has completed it unless that pass is
/// running now, which only the viewport being drawn and the viewports it is drawn inside can
/// be, at any depth: an immediate viewport's pass runs inside its parent's
/// (`egui-0.38.0/src/context.rs:4698-4753`), so one of them in its first pass wrote its parts
/// since the root viewport last completed a pass. `others` holds only the viewports whose
/// parts were last written before that, as each generation records it.
fn forget_closed_viewports(ctx: &egui::Context, others: Vec<egui::ViewportId>) {
    let closed: Vec<egui::ViewportId> = others
        .into_iter()
        .filter(|&v| ctx.cumulative_pass_nr_for(v) == 0)
        .collect();
    if closed.is_empty() {
        return;
    }
    ctx.data_mut(|d| {
        let store = d.get_temp_mut_or_default::<PartsStore>(store_key());
        for v in &closed {
            store.0.remove(v);
        }
    });
}

/// The parts of the widgets of this crate drawn in each viewport, in one entry of the
/// `Context`'s data, which egui never clears of temporary values
/// (`egui/src/util/id_type_map.rs:375`); per viewport, as egui counts passes per viewport
/// (`Context::cumulative_pass_nr`).
#[derive(Clone, Default)]
struct PartsStore(egui::ViewportIdMap<Generations>);

/// A viewport's parts: the generation of its latest pass a widget recorded parts in, and of
/// the one before it, which the next pass's first record drops.
#[derive(Clone, Default)]
struct Generations {
    current: Generation,
    previous: Generation,
}

impl Generations {
    /// The parts of the widget answering with `id`, from the later generation first.
    fn get(&self, id: egui::Id) -> Option<&Parts> {
        self.current
            .parts
            .get(&id)
            .or_else(|| self.previous.parts.get(&id))
    }
}

/// The parts the widgets drawn in the pass numbered `pass` recorded, by widget id, and the
/// number of the root viewport's pass their last record was written in (its count of
/// completed passes then, `Context::cumulative_pass_nr_for`).
#[derive(Clone, Default)]
struct Generation {
    pass: u64,
    root_pass: u64,
    parts: egui::IdMap<Parts>,
}

/// Where the parts are kept in the `Context`'s data.
fn store_key() -> egui::Id {
    egui::Id::unique("native-theme-egui-widgets::parts")
}

/// `rect` mirrored in `within`: as far from its right edge as it was from its left, as high.
pub(crate) fn mirrored(rect: egui::Rect, within: egui::Rect) -> egui::Rect {
    let across = within.left() + within.right();
    rect.translate(egui::vec2(across - rect.left() - rect.right(), 0.0))
}

/// How far `rect` moves to its mirror place in `within`, at `ppp` physical pixels a point: by
/// whole pixels, so that what stood on the pixel grid stays on it.
pub(crate) fn across(rect: egui::Rect, within: egui::Rect, ppp: f32) -> f32 {
    let by = mirrored(rect, within).left() - rect.left();
    (by * ppp).round() / ppp
}

/// Moves each shape `ui` painted in its layer since `first` was the next to its mirror place in
/// `within`, by whole pixels, each as it is drawn: a control from right to left is the mirror
/// image of itself, its letters, marks and pictures unturned (kde-more.md K246).
pub(crate) fn mirror_shapes(ui: &egui::Ui, first: egui::layers::ShapeIdx, within: egui::Rect) {
    let ppp = ui.ctx().pixels_per_point();
    crate::text::each_shape(ui, first, |shape| {
        let rect = match &*shape {
            egui::Shape::Noop => return,
            egui::Shape::Text(text) => text.galley.rect.translate(text.pos.to_vec2()),
            shape => shape.visual_bounding_rect(),
        };
        if rect.is_finite() {
            shape.translate(egui::vec2(across(rect, within, ppp), 0.0));
        }
    });
}

/// `rect` less its `margin`.
pub(crate) fn inside(rect: egui::Rect, margin: egui::epaint::MarginF32) -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(rect.min.x + margin.left, rect.min.y + margin.top),
        egui::pos2(rect.max.x - margin.right, rect.max.y - margin.bottom),
    )
}

/// Where a check box's or a radio button's `response` holds its box and its label: a block in
/// the layout's frame, less its `margin`, aligned in it by the style's `align`, else the layout's,
/// as wide as they are where they fit, the whole width where they wrap
/// (`egui/src/atomics/container_atom.rs`, `SizedContainerAtom::paint_at`).
pub(crate) fn block(
    ui: &egui::Ui,
    response: &egui::Response,
    align: Option<egui::Align2>,
    margin: egui::epaint::MarginF32,
) -> egui::Rect {
    let inner = inside(response.rect, margin);
    let align = align.unwrap_or_else(|| ui.layout().align2());
    let block = match response.intrinsic_size() {
        Some(size) => {
            let [x, y] = [size.x - margin.sum().x, size.y - margin.sum().y];
            egui::vec2(x.min(inner.width()), y.min(inner.height()))
        }
        None => inner.size(),
    };
    align.align_size_within_rect(block, inner)
}

/// The rectangle of a text atom laid out after an atom whose cell is `before`, `gap` apart, as
/// egui 0.37's `WidgetAtom` places it: at the start of the cell after the gap, centred on the
/// row (`egui-0.37.0/src/atomics/container_atom.rs`, `SizedContainerAtom::paint_at`; an atom's
/// `align` is `CENTER_CENTER`, `egui-0.37.0/src/atomics/atom.rs:64`).
pub(crate) fn text_after(before: egui::Rect, gap: f32, size: egui::Vec2) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(before.right() + gap, before.center().y - 0.5 * size.y),
        size,
    )
}

/// The rectangle of a text atom laid out before an atom whose cell is `after`, `gap` apart, as
/// [`text_after`] places one after it: ending at the start of the gap, centred on the row.
pub(crate) fn text_before(after: egui::Rect, gap: f32, size: egui::Vec2) -> egui::Rect {
    egui::Rect::from_min_size(
        egui::pos2(after.left() - gap - size.x, after.center().y - 0.5 * size.y),
        size,
    )
}

/// How many widgets' parts the store keeps for `ctx`'s viewport.
#[cfg(test)]
pub(crate) fn stored(ctx: &egui::Context) -> usize {
    let viewport = ctx.viewport_id();
    ctx.data_mut(|d| {
        let store = d.get_temp_mut_or_default::<PartsStore>(store_key());
        store.0.get(&viewport).map_or(0, |generations| {
            generations.current.parts.len() + generations.previous.parts.len()
        })
    })
}

/// The viewports the store keeps parts for.
#[cfg(test)]
pub(crate) fn stored_viewports(ctx: &egui::Context) -> Vec<egui::ViewportId> {
    ctx.data_mut(|d| {
        let store = d.get_temp_mut_or_default::<PartsStore>(store_key());
        store.0.keys().copied().collect()
    })
}
