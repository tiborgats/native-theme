//! egui's own `Slider` and `RangeSlider` in a slider's scope, each part as the theme states it
//! where egui paints two of them from one slot of its style: the resting handle is filled from
//! the rail's `inactive.bg_fill` and outlined in `fg_stroke`, which letters the number beside it;
//! the box of that number takes the rail's corners and the expansion that gives the handle its
//! diameter, and its selected text the rail's filled part's colour; and the line of that box as a
//! field takes the selected text's colour, not a field's. Each is laid over what egui
//! painted, once the scope's contents are added; and the handle, which has no shadow in egui,
//! casts the layers `slider.thumb` states in its state.

use std::sync::Arc;

use egui::emath::GuiRounding as _;
use egui::epaint::{RectShape, StrokeKind, WHITE_UV};
use egui::layers::ShapeIdx;
use egui::style::WidgetVisuals;
use egui::widget_style::WidgetState as Entry;
use egui::{Color32, Rect, Shape, Stroke, Ui, Vec2, WidgetRect};
use native_theme::{
    CornerCurve, Orientation, PartStated, PartStyle, ResolvedTheme, StyleQuery, WidgetState as S,
};

use crate::shadow::{inside_line, shadow_round};
use crate::{edge_cover, fill_of, stroke_color_of, stroke_color_over, stroke_width_of};

/// How far two lengths egui computed apart may lie and still be one, in points.
const SAME: f32 = 0.01;

/// The slider's `cell` with its number's line on whole pixels of `ctx`
/// (`spacing.extra_text_line_spacing`, which the cell has at 0): egui lays the row of the number
/// at rest on them, and gives the field a click turns it into the font's own row height, which is
/// up to half a pixel more and would move what lies under it.
pub(crate) fn number_on_pixels(ctx: &egui::Context, cell: Arc<egui::Style>) -> Arc<egui::Style> {
    let Some(font) = cell.text_styles.get(&cell.drag_value_text_style) else {
        return cell;
    };
    let row = ctx.fonts_mut(|f| f.row_height(font));
    let over = row - row.round_to_pixels(ctx.pixels_per_point());
    if over <= 0.0 {
        return cell;
    }
    let mut cell = egui::Style::clone(&cell);
    cell.spacing.extra_text_line_spacing = -over;
    Arc::new(cell)
}

/// The sliders a slider's scope holds, from before its contents are added
/// ([`OwnSliders::begin`]) to after ([`OwnSliders::finish`]).
#[derive(Clone, Debug)]
pub(crate) struct OwnSliders {
    first: ShapeIdx,
    /// The scope's style before its contents are added: what egui painted from another is the
    /// application's own.
    cell: Arc<egui::Style>,
}

/// One slider's rail, as egui laid it.
struct Rail {
    widget: WidgetRect,
    vertical: bool,
    /// How far what egui painted of it is moved down, to the middle of the number beside it.
    down: Option<f32>,
    /// The widgets egui lays over a `RangeSlider`'s two handles; empty for a `Slider`, whose one
    /// handle is the slider's.
    handles: Vec<WidgetRect>,
}

impl Rail {
    /// Whether `part`, a shape's box, is where egui paints the groove, its filled part and the
    /// handles, in whatever style: its middle on the rail's own line, and no longer than the rail.
    fn holds(&self, part: Rect) -> bool {
        let (place, middle) = (self.widget.rect, part.center());
        let (off, longer) = if self.vertical {
            (middle.x - place.center().x, part.height() - place.height())
        } else {
            (middle.y - place.center().y, part.width() - place.width())
        };
        off.abs() < SAME && longer < SAME && place.expand(SAME).contains(middle)
    }

    /// The box of the whole slider as `r` states it: egui's, across the rail at least
    /// `slider.container`'s least size thick where that is stated, the rail in its middle. egui
    /// makes the handle, the way it goes and the box of the number from the height it lays the
    /// slider at, so the layout stays egui's and this box may reach past it.
    fn control(&self, r: &ResolvedTheme) -> Rect {
        let laid = self.widget.rect;
        let container = |orientation| {
            let query = StyleQuery::new(S::NONE).orientation(orientation);
            r.slider.container(query).min_size
        };
        let (least, own) = if self.vertical {
            let [width, _] = container(Orientation::Vertical);
            (width, laid.width())
        } else {
            let [_, height] = container(Orientation::Horizontal);
            (height, laid.height())
        };
        let Some(least) = least.filter(|least| least.is_finite() && *least > own) else {
            return laid;
        };
        let side = 0.5 * (least - own);
        laid.expand2(if self.vertical {
            Vec2::new(side, 0.0)
        } else {
            Vec2::new(0.0, side)
        })
    }
}

impl OwnSliders {
    pub(crate) fn begin(ui: &Ui) -> Self {
        let layer = ui.layer_id();
        Self {
            first: ui.ctx().graphics_mut(|g| g.entry(layer).next_idx()),
            cell: Arc::clone(ui.style()),
        }
    }

    /// Lays the parts of the sliders `ui`'s contents added, the widgets on its layer from the
    /// `laid`th on, over egui's as `r` states them, `base` the style a push button is drawn in
    /// outside the scope, `disabled` whether the scope is the disabled slider's.
    pub(crate) fn finish(
        self,
        ui: &Ui,
        laid: usize,
        r: &ResolvedTheme,
        base: &egui::Style,
        disabled: bool,
    ) {
        let (ctx, layer) = (ui.ctx(), ui.layer_id());
        let widgets: Vec<WidgetRect> = ctx.viewport(|v| {
            let all = v.this_pass.widgets.get_layer(layer);
            all.skip(laid).copied().collect()
        });
        let rails = rails(ui, &widgets);
        let boxes: Vec<(WidgetRect, Entry)> = widgets
            .iter()
            .filter(|w| is_number(w))
            .filter_map(|w| Some((*w, ctx.read_response(w.id)?.widget_state())))
            .collect();
        if rails.is_empty() && boxes.is_empty() {
            return;
        }
        let whole = ui.opacity();
        let paint = Paint {
            ui,
            r,
            base,
            cell: &self.cell,
            disabled,
            shown: [whole, whole * ui.visuals().disabled_alpha()],
        };
        let painted: Vec<(usize, Shape, Rect)> = ctx.graphics(|g| {
            let all = g.get(layer).map(|list| list.all_entries());
            all.into_iter()
                .flatten()
                .enumerate()
                .skip(self.first.0)
                .map(|(at, clipped)| (at, clipped.shape.clone(), clipped.clip_rect))
                .collect()
        });
        // outside the accessor: a widget's response is read from the context too
        for (at, mut shape, clip) in painted {
            let laid_over = rails.iter().any(|rail| paint.rail(&mut shape, clip, rail))
                || boxes
                    .iter()
                    .any(|(w, entry)| paint.number(&mut shape, w, *entry));
            if laid_over {
                ctx.graphics_mut(|g| {
                    g.entry(layer)
                        .mutate_shape(ShapeIdx(at), |clipped| clipped.shape = shape);
                });
            }
        }
        for rail in &rails {
            // the ring `slider.container` states goes round the whole slider, as thick as that
            // states it, also from the handle of a `RangeSlider` that has the focus
            let lowered = Vec2::new(0.0, rail.down.unwrap_or_default());
            let slider = rail.control(r).translate(lowered);
            for widget in std::iter::once(&rail.widget).chain(&rail.handles) {
                crate::register_focus_container(ctx, widget.id, slider, ui.clip_rect());
            }
            let Some(down) = rail.down else {
                continue;
            };
            // the focus ring goes round each part where it is drawn, a `RangeSlider`'s round the
            // handle that has the focus. The pointer finds the handle there by egui's
            // `interact_radius`: a second `Ui::interact` of the slider, after the number's, would
            // take the keyboard focus back from the number
            let corners = base.visuals.widgets.active.corner_radius;
            for widget in std::iter::once(&rail.widget).chain(&rail.handles) {
                let lowered = widget.rect.translate(Vec2::new(0.0, down));
                crate::register_focus_shape(ctx, widget.id, lowered, corners);
            }
        }
    }
}

/// Whether `w` is the box of a number: a `DragValue` senses clicks and drags, its text field too.
fn is_number(w: &WidgetRect) -> bool {
    w.sense.senses_click() && w.sense.senses_drag()
}

/// Whether `w` is a slider's: egui's `Slider` and `RangeSlider` sense drags alone.
fn is_rail(w: &WidgetRect) -> bool {
    w.sense.senses_drag() && !w.sense.senses_click()
}

/// The sliders among `widgets`, in the order they were laid.
fn rails(ui: &Ui, widgets: &[WidgetRect]) -> Vec<Rail> {
    let mut rails = Vec::new();
    let mut rest = widgets.iter();
    while let Some(widget) = rest.next() {
        if !is_rail(widget) {
            continue;
        }
        let after = || rest.clone().take_while(|w| !is_rail(w));
        let ids = [widget.id.with("low"), widget.id.with("high")];
        let handles = after().filter(|w| ids.contains(&w.id)).copied().collect();
        let vertical = widget.rect.height() > widget.rect.width();
        // the number laid next in the rail's row, which egui lays from the rail's top on at its
        // own height
        let beside = after().find(|w| is_number(w)).filter(|number| {
            let (number, rail) = (number.rect, widget.rect);
            let apart = number.left() >= rail.right() || number.right() <= rail.left();
            !vertical && apart && number.y_range().intersects(rail.y_range())
        });
        let ppp = ui.pixels_per_point();
        let down = beside
            .map(|number| number.rect.center().y - widget.rect.center().y)
            .map(|down| (down * ppp).round() / ppp)
            .filter(|down| down.is_finite() && *down != 0.0);
        rails.push(Rail {
            widget: *widget,
            vertical,
            down,
            handles,
        });
    }
    rails
}

/// `color` as egui's painter stores it at the opacity `shown`.
fn faded(color: Color32, shown: f32) -> Color32 {
    if shown < 1.0 {
        color.gamma_multiply(shown)
    } else {
        color
    }
}

/// What the scope's parts are painted from.
struct Paint<'a> {
    ui: &'a Ui,
    r: &'a ResolvedTheme,
    base: &'a egui::Style,
    /// The scope's style before its contents were added.
    cell: &'a egui::Style,
    disabled: bool,
    /// The opacities a widget in the scope may be painted at: the scope's, and a disabled
    /// widget's in it.
    shown: [f32; 2],
}

impl Paint<'_> {
    /// The entry a handle filled in `fill` and outlined in `stroke` was painted in, `reach` what it
    /// reaches past egui's own radius, and its opacity; of two alike the one of the state egui
    /// draws rather than the other. `None` where it was painted from a style or at an opacity the
    /// application gave it in the scope.
    fn entry(&self, fill: Color32, stroke: Stroke, reach: f32) -> Option<(Entry, f32)> {
        let widgets = &self.cell.visuals.widgets;
        let painted = |entry: &WidgetVisuals, shown: f32| {
            (entry.expansion - reach).abs() < SAME
                && faded(entry.bg_fill, shown) == fill
                && entry.fg_stroke.width == stroke.width
                && faded(entry.fg_stroke.color, shown) == stroke.color
        };
        [
            Entry::Active,
            Entry::Hovered,
            Entry::Inactive,
            Entry::Noninteractive,
        ]
        .into_iter()
        .find_map(|entry| {
            let shown = self.shown.into_iter();
            let mut shown = shown.filter(|shown| painted(widgets.state(entry), *shown));
            shown.next().map(|shown| (entry, shown))
        })
    }

    /// The state of the handle of `rail` at `center`, painted in `entry`.
    fn state(&self, rail: &Rail, center: egui::Pos2, entry: Entry) -> S {
        if self.disabled {
            return S::DISABLED;
        }
        let ctx = self.ui.ctx();
        let Some(whole) = ctx
            .read_response(rail.widget.id)
            .filter(|whole| whole.enabled())
        else {
            return S::NONE;
        };
        let far = |w: &WidgetRect| w.rect.center().distance(center);
        let nearest = rail.handles.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        let id = nearest.map_or(rail.widget.id, |w| w.id);
        let focused = ctx.input(|i| i.focused) && ctx.memory(|m| m.has_focus(id));
        // egui paints the handle with the focus as the held one: of two, the one the pointer is
        // nearer to along the rail is held
        let along = |at: egui::Pos2| if rail.vertical { at.y } else { at.x };
        let nearer = |own: &WidgetRect, at: egui::Pos2| {
            let off = |w: &WidgetRect| (along(w.rect.center()) - along(at)).abs();
            rail.handles.iter().all(|w| off(own) <= off(w))
        };
        let at = whole.interact_pointer_pos();
        let grabbed = nearest.zip(at).is_none_or(|(own, at)| nearer(own, at));
        let held =
            whole.is_pointer_button_down_on() && entry == Entry::Active && (!focused || grabbed);
        // one handle of two is hovered where egui painted it so
        let hovered = whole.hovered() && (rail.handles.is_empty() || entry == Entry::Hovered);
        let mut state = S::NONE;
        if held {
            state |= S::PRESSED | S::HOVER;
        } else if hovered {
            state |= S::HOVER;
        }
        if focused {
            state |= S::FOCUSED;
            if crate::focus_by_key(ctx, id) {
                state |= S::FOCUS_VISIBLE;
            }
        }
        state
    }

    /// `slider.thumb` in `state`, of a slider that runs up where `vertical`.
    fn thumb_part(&self, state: S, vertical: bool) -> PartStyle {
        let orientation = if vertical {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        };
        let query = StyleQuery::new(state).orientation(orientation);
        self.r.slider.thumb(query)
    }

    /// The handle's fill and outline in `state` at the whole opacity, `own` the entry of it: as
    /// the theme states them for the state; a hovered or pressed fill no rule states for the
    /// state egui's own (0.8.0 spec §10, rule 0), which the scope's entry holds.
    fn thumb(&self, state: S, vertical: bool, own: &WidgetVisuals) -> (Color32, Stroke) {
        let part = self.thumb_part(state, vertical);
        let unstated =
            state.intersects(S::HOVER | S::PRESSED) && !part.from_state.contains(PartStated::FILL);
        let fill = fill_of(&part, "slider.thumb(NONE).fill")
            .ok()
            .flatten()
            .filter(|_| !unstated)
            .unwrap_or(own.bg_fill);
        let stroke = match (stroke_width_of(&part), stroke_color_of(&part)) {
            (Some(width), Some(color)) if width.is_finite() && width > 0.0 => {
                Stroke::new(width, stroke_color_over(&part, color, Some(fill)))
            }
            (Some(_), _) => Stroke::NONE,
            (None, _) => own.fg_stroke,
        };
        (fill, stroke)
    }

    /// Lays the part of `rail` that `shape`, seen through `clip`, is over it: the handle in the
    /// theme's fill and outline at the diameter it has, with its layers ([`Self::cast`]), unless it
    /// has a look of the application's own, and each part where [`Rail::down`] puts it. Whether
    /// `shape` is one of the rail's.
    fn rail(&self, shape: &mut Shape, clip: Rect, rail: &Rail) -> bool {
        let place = rail.widget.rect;
        // the state of a handle in the theme's look, and its opacity
        let mut themed = None;
        let across = |rect: Rect| {
            if rail.vertical {
                rect.width()
            } else {
                rect.height()
            }
        };
        // egui's handle (egui 0.38.1 `src/widgets/slider_core.rs`, `handle_radius`)
        let radius = across(place) / 2.5;
        let mut look = |entry: Entry, center: egui::Pos2, shown: f32| {
            let own = self.cell.visuals.widgets.state(entry);
            let state = self.state(rail, center, entry);
            themed = Some((state, shown));
            let (fill, stroke) = self.thumb(state, rail.vertical, own);
            let line = Stroke::new(stroke.width, faded(stroke.color, shown));
            (faded(fill, shown), line)
        };
        match shape {
            Shape::Circle(circle) if rail.holds(Rect::from_pos(circle.center)) => {
                let reach = circle.radius - radius;
                if let Some((entry, shown)) = self.entry(circle.fill, circle.stroke, reach) {
                    let (fill, stroke) = look(entry, circle.center, shown);
                    // epaint strokes a circle outside its radius
                    circle.radius = (circle.radius + circle.stroke.width - stroke.width).max(0.0);
                    (circle.fill, circle.stroke) = (fill, stroke);
                }
            }
            Shape::Rect(rect) if rail.holds(rect.rect) => {
                let reach = across(rect.rect) / 2.0 - radius;
                if let Some((entry, shown)) = self.entry(rect.fill, rect.stroke, reach) {
                    let (fill, stroke) = look(entry, rect.rect.center(), shown);
                    // the scope's expansion leaves room for a line round the handle, which a
                    // rectangle has inside it
                    rect.rect = rect.rect.expand(rect.stroke.width);
                    (rect.fill, rect.stroke) = (fill, stroke);
                }
            }
            _ => return false,
        }
        if let Some(down) = rail.down {
            shape.translate(Vec2::new(0.0, down));
        }
        if let Some((state, shown)) = themed {
            self.cast(shape, clip, &self.thumb_part(state, rail.vertical), shown);
        }
        true
    }

    /// Gives `handle`, a handle where it is drawn, the layers `part`, its part in its state,
    /// states, seen through `clip` at the opacity `shown`: the outer ones under it, over the rail,
    /// the inner ones over it. It stays as it is where the part states none.
    fn cast(&self, handle: &mut Shape, clip: Rect, part: &PartStyle, shown: f32) {
        let Some(layers) = part.shadows.as_deref() else {
            return;
        };
        if !part.stated.contains(PartStated::SHADOWS) || layers.is_empty() {
            return;
        }
        let ctx = self.ui.ctx();
        let ppp = ctx.pixels_per_point();
        let (place, fill, line) = match &*handle {
            Shape::Circle(circle) => {
                // epaint strokes a circle outside its radius
                let across = 2.0 * (circle.radius + circle.stroke.width);
                let rect = Rect::from_center_size(circle.center, Vec2::splat(across));
                let round = ([f32::INFINITY; 4], CornerCurve::Circular);
                ((rect, round), circle.fill, circle.stroke)
            }
            Shape::Rect(rect) => {
                let snapped = ctx.tessellation_options(|o| o.round_rects_to_pixels);
                let place = if snapped {
                    rect.rect.round_to_pixels(ppp)
                } else {
                    rect.rect
                };
                let corners = crate::shadow_corners(rect.corner_radius, part);
                ((place, corners), rect.fill, rect.stroke)
            }
            _ => return,
        };
        let seen = (edge_cover(fill, line.width, line, ppp), clip);
        let inside = inside_line(place.0, place.1, part);
        let under = shadow_round(ctx, place, seen, (layers, false), shown);
        let over = shadow_round(ctx, inside, seen, (layers, true), shown);
        if under.is_none() && over.is_none() {
            return;
        }
        let own = std::mem::replace(handle, Shape::Noop);
        let all = under.into_iter().chain([own]).chain(over);
        *handle = Shape::Vec(all.collect());
    }

    /// Gives the frame `rect` of `number` the line `input.field` states with the focus, where the
    /// number has it and is the field to type in: egui lines such a field in the scope's
    /// `selection.stroke`, the selected text's colour. Lines that differ by side are painted on the
    /// frame ([`crate::paint_edges`]). A line from another style is the application's own and
    /// stays, and so does egui's where the theme states none.
    fn field_line(&self, rect: &mut RectShape, number: &WidgetRect) {
        if !self.ui.memory(|m| m.has_focus(number.id)) {
            return;
        }
        let egui = self.cell.visuals.selection.stroke;
        let shown = self.shown.into_iter().find(|shown| {
            rect.stroke.width == egui.width && rect.stroke.color == faded(egui.color, *shown)
        });
        let Some(shown) = shown else {
            return;
        };
        let field = self.r.input.field(S::FOCUSED);
        match (stroke_width_of(&field), stroke_color_of(&field)) {
            (Some(width), Some(color)) if width.is_finite() && width > 0.0 => {
                let line = stroke_color_over(&field, color, Some(rect.fill));
                rect.stroke = Stroke::new(width, faded(line, shown));
            }
            (Some(_), _) => rect.stroke = Stroke::NONE,
            (None, _) if crate::mapping::edge_lines(&field).is_some() => {
                rect.stroke = Stroke::NONE;
                crate::paint_edges(self.ui.painter(), rect.rect, &field);
            }
            (None, _) => {}
        }
    }

    /// Lays what egui painted of the box of a number at `number`, in the entry `entry`, as the
    /// theme's push button: its frame where a button's is, with a button's corners, and the
    /// selection of the text typed in it in the text selection's fill; while it is typed in, its
    /// line is a text field's ([`Self::field_line`]). Whether `shape` changed.
    fn number(&self, shape: &mut Shape, number: &WidgetRect, entry: Entry) -> bool {
        let style = self.cell;
        let own = style.visuals.widgets.state(entry);
        let button = self.base.visuals.widgets.state(entry);
        match shape {
            Shape::Rect(rect) if rect.stroke_kind == StrokeKind::Inside => {
                let painted = number.rect.expand(own.expansion.round());
                let near = |a: egui::Pos2, b: egui::Pos2| (a - b).abs().max_elem() < SAME;
                if !(near(rect.rect.min, painted.min) && near(rect.rect.max, painted.max)) {
                    return false;
                }
                rect.rect = number.rect.expand(button.expansion.round());
                if rect.corner_radius == own.corner_radius {
                    rect.corner_radius = button.corner_radius;
                    // the focus ring's corners follow the box's, the scope's are the rail's
                    crate::register_focus_shape(
                        self.ui.ctx(),
                        number.id,
                        number.rect,
                        self.base.visuals.widgets.active.corner_radius,
                    );
                }
                self.field_line(rect, number);
                true
            }
            Shape::Text(text) if number.rect.contains(text.visual_bounding_rect().center()) => {
                let selected = style.visuals.selection.bg_fill;
                let text_selection = self.base.visuals.selection.bg_fill;
                let holds = |v: &egui::epaint::Vertex| v.uv == WHITE_UV && v.color == selected;
                let lit = |row: &egui::epaint::text::PlacedRow| {
                    row.visuals.mesh.vertices.iter().any(holds)
                };
                if !text.galley.rows.iter().any(lit) {
                    return false;
                }
                let galley = std::sync::Arc::make_mut(&mut text.galley);
                for placed in galley.rows.iter_mut().filter(|row| lit(row)) {
                    let row = std::sync::Arc::make_mut(&mut placed.row);
                    for vertex in row.visuals.mesh.vertices.iter_mut().filter(|v| holds(v)) {
                        vertex.color = text_selection;
                    }
                }
                true
            }
            _ => false,
        }
    }
}
