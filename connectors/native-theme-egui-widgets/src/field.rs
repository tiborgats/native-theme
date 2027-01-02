//! The single-line text field inside a widget of this crate: egui's `TextEdit` in the theme's
//! field.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    Corners, Direction, InputInteraction, PartStyle, RasterRule, ResolvedTheme, WidgetState,
};
use native_theme_egui::{
    PixelGrid, Role, ThemeAtlas, edge_strokes_of, input_frame, paint_edges, stroke_width_of,
};

use crate::text::{self, each_shape, next_shape};
use crate::{fade, part_boxes, reads, scope, spin_box};

/// The field `id` in `Role::Input`'s scope, in `input.field`'s frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Field {
    pub(crate) id: egui::Id,
    /// Its width with the frame; what its text needs where `None`.
    pub(crate) width: Option<f32>,
    pub(crate) enabled: bool,
    /// The room kept for a column of arrows, from the trailing edge of the frame; the field's
    /// own padding where less.
    pub(crate) trailing: f32,
    /// What it stands in instead of `input.field`'s frame.
    pub(crate) bare: Option<Bare>,
    /// Its least height with the frame where it is not the text field's
    /// (`input.field(NONE).min_size[1]`): an editable combo box's `combo_box.edit_height`.
    pub(crate) least: Option<f32>,
    /// The corners of its box and of its focus ring where they are not `input.field`'s: an
    /// editable combo box's, `combo_box.edit_field`'s or `combo_box.field`'s.
    pub(crate) corners: Option<Corners>,
    /// Escape passes on and leaves the focus in the field, where egui lets go of it
    /// ([`keeps_escape`]).
    pub(crate) escape: bool,
}

/// The ground of a field without a frame of its own.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bare {
    pub(crate) frame: egui::Frame,
    /// Its least height with the frame.
    pub(crate) height: f32,
}

impl Field {
    /// The field of `text`, as high as `input.field(NONE).min_size[1]`, the text centred in the
    /// height at the left, from right to left too: a field's text goes by its own direction, not
    /// the window's (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K246), which egui does
    /// not tell: KDE's rule where the theme states `input.interaction` `QLineEdit`, and egui's
    /// own field, which knows no direction, puts it there too where it states none; a line the theme states on some sides only is painted over
    /// the frame (`connector::paint_edges`), and `over` then draws on the field in its scope,
    /// given its response and its text's place. With the response, the width at which the longest
    /// of `also` fits, or the text it shows where there is none.
    pub(crate) fn show(
        self,
        ui: &mut egui::Ui,
        text: &mut String,
        also: &[String],
        over: impl FnOnce(&mut egui::Ui, &egui::Response, egui::Rect),
    ) -> (egui::Response, f32) {
        self.show_hinted(ui, text, also, None, over)
    }

    /// [`Self::show`], with `hint` shown in the empty field, as egui's `TextEdit::hint_text`.
    pub(crate) fn show_hinted(
        self,
        ui: &mut egui::Ui,
        text: &mut String,
        also: &[String],
        hint: Option<egui::WidgetText>,
        over: impl FnOnce(&mut egui::Ui, &egui::Response, egui::Rect),
    ) -> (egui::Response, f32) {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
        let rtl = r.is_some_and(|r| r.context.direction == Direction::Rtl);
        let caller = fade::Caller::of(ui);
        scope::open(ui, Role::Input, self.enabled, |ui| {
            let bare = self.bare;
            let cornered = reads::with_corners(PartStyle::default(), self.corners);
            let radii = reads::corner_radii(&cornered);
            if let Some(radii) = radii {
                let w = &mut ui.visuals_mut().widgets;
                for look in [
                    &mut w.noninteractive,
                    &mut w.inactive,
                    &mut w.hovered,
                    &mut w.active,
                    &mut w.open,
                ] {
                    look.corner_radius = radii;
                }
            }
            let own = r
                .filter(|_| bare.is_none())
                .and_then(|r| input_frame(ui, self.id, r).ok());
            let dimmed = r.filter(|_| !ui.is_enabled()).map(|r| own_disabled(r, own));
            if let Some(hint) = dimmed.and_then(|own| own.hint) {
                ui.visuals_mut().weak_text_color = Some(hint);
            }
            let least = r
                .and_then(|r| r.input.field(WidgetState::NONE).min_size[1])
                .and_then(scope::length)
                .unwrap_or(ui.spacing().interact_size.y);
            let least = bare.map_or(least, |bare| bare.height);
            let least = self.least.unwrap_or(least);
            // the field's own line, where it states one beside the body's (K174)
            if let Some(line) = r.and_then(|r| text::line_height(&r.input.text(WidgetState::NONE)))
            {
                let font = egui::TextStyle::Body.resolve(ui.style());
                let row = ui.fonts_mut(|fonts| fonts.row_height(&font));
                ui.spacing_mut().extra_text_line_spacing = line - row;
            }
            // a bare field's line box down to a whole device pixel, where egui would round it up
            // past the stated height; `placed` puts the text on its row
            if bare.is_some() {
                let font = egui::TextStyle::Body.resolve(ui.style());
                let row = ui.fonts_mut(|fonts| fonts.row_height(&font));
                let ppp = ui.pixels_per_point();
                let spacing = &mut ui.spacing_mut().extra_text_line_spacing;
                let whole = ((row + *spacing) * ppp).floor() / ppp;
                *spacing = whole - row;
            }
            // egui lays a field no lower than its theme's least (`TextEditStyle`), the scope's
            // text field's, which is not one's with a height of its own
            if bare.is_some() || self.least.is_some() {
                ui.spacing_mut().interact_size.y = least;
            }
            let mut frame = own
                .or(bare.map(|bare| bare.frame))
                .unwrap_or_else(|| stock_frame(ui, self.id));
            let total = frame.total_margin();
            // whole pixels as egui's margins are
            let column = self.trailing.ceil();
            let side = if rtl {
                (column - total.left, &mut frame.inner_margin.left)
            } else {
                (column - total.right, &mut frame.inner_margin.right)
            };
            if side.0 > 0.0 {
                *side.1 = side.1.saturating_add(egui::Margin::from(side.0).left);
            }
            let words = also
                .is_empty()
                .then_some(text.as_str())
                .into_iter()
                .chain(also.iter().map(String::as_str))
                .map(|words| {
                    egui::WidgetText::from(words)
                        .into_galley(
                            ui,
                            Some(egui::TextWrapMode::Extend),
                            f32::INFINITY,
                            egui::TextStyle::Body,
                        )
                        .size()
                        .x
                })
                .fold(0.0, f32::max);
            let fits = words + frame.total_margin().sum().x;
            let width = self.width.unwrap_or(fits);
            let mut edit = egui::TextEdit::singleline(text)
                .id(self.id)
                .desired_width(width)
                .min_size(egui::vec2(width, least))
                .align(egui::Align2::LEFT_CENTER)
                .frame(frame);
            if let Some(hint) = hint {
                edit = edit.hint_text(hint);
            }
            if self.escape {
                let filter = edit.get_event_filter();
                edit = edit.event_filter(egui::EventFilter {
                    escape: true,
                    ..filter
                });
            }
            spin_box::spare_field(ui.ctx(), self.id);
            let first = next_shape(ui);
            let out = edit.show(ui);
            let mut words = egui::Rect::from_min_size(out.galley_pos, out.galley.size());
            let response = out.response.response;
            let top = words.top();
            if let Some(to) = r.and_then(|r| placed(ui, r, &out.galley, top, response.rect)) {
                let down = to - top;
                words = words.translate(egui::vec2(0.0, down));
                lower(ui, first, down);
            }
            if let Some(r) = r.filter(|_| own.is_some()) {
                edges(ui, &response, r, self.corners.filter(|_| radii.is_some()));
            }
            over(ui, &response, words);
            if let Some(own) = dimmed {
                let [button_fill, button_line] = own.step_button;
                let own = [
                    own.fill,
                    own.line,
                    own.edge,
                    own.text,
                    own.hint,
                    own.step_arrow,
                    button_fill,
                    button_line,
                    own.chevron,
                ];
                fade::settle(
                    ui,
                    first,
                    caller.taken(ui),
                    own.map(|own| own.map(fade::own)),
                );
            }
            curved(ui, first, &cornered);
            (response, fits)
        })
    }
}

/// The colours the theme gives a disabled field's parts of their own ([`fade::own_disabled`]).
#[derive(Clone, Copy, Debug)]
struct OwnDisabled {
    fill: Option<egui::Color32>,
    /// Its line as the frame paints it, and as [`edges`] does.
    line: Option<egui::Color32>,
    edge: Option<egui::Color32>,
    text: Option<egui::Color32>,
    hint: Option<egui::Color32>,
    /// A spin box's arrows and an editable drop-down's.
    step_arrow: Option<egui::Color32>,
    /// The fill and the line of a spin box's two buttons in a row.
    step_button: [Option<egui::Color32>; 2],
    chevron: Option<egui::Color32>,
}

/// The colours `r` gives a disabled field of its own, the fill and the line where `frame` is the
/// theme's.
fn own_disabled(r: &ResolvedTheme, frame: Option<egui::Frame>) -> OwnDisabled {
    let off = WidgetState::DISABLED;
    let field = |q| r.input.field(q);
    let fill = fade::own_disabled(off, |q| {
        reads::fill_of(&field(q), "input.field(DISABLED).fill")
            .ok()
            .flatten()
    });
    let line = fade::own_disabled(off, |q| reads::stroke_color_of(&field(q)));
    OwnDisabled {
        fill: fill.and(frame).map(|frame| frame.fill),
        line: line.and(frame).map(|frame| frame.stroke.color),
        edge: line.filter(|_| frame.is_some()),
        text: fade::own_disabled_label(off, |q| r.input.text(q)),
        hint: fade::own_disabled_label(off, |q| r.input.placeholder(q)),
        // an opacity stated there is the step button's own, which the field's fade comes over
        // (gnome-rows.md GN-89.31)
        step_arrow: fade::own_disabled(off, |q| reads::icon_ink(&r.input.step_arrow(q)))
            .and_then(|_| reads::icon(&r.input.step_arrow(off))),
        step_button: spin_box::own_disabled_button(r),
        chevron: fade::own_disabled(off, |q| reads::icon(&r.combo_box.edit_chevron(q))),
    }
}

/// Where the top of `galley`, which egui has put at `top` in a field at `field`, is for its text
/// to stand where Qt puts a field's (kde-more.md K240): in a box `input.text_box_height` high, in
/// the field's middle, its top on the next whole point, the baseline `input.text`'s
/// `centre_baseline` below that box's middle, on a whole pixel, the nearest, a half the lower one
/// (below scale 1 under `RasterRule::QtRaster` the upper one, K1068). Round the field's own middle where
/// the theme states no such height, and `None` where it states no baseline. An empty text is
/// placed as a digit is, so that the caret stands still at the first letter. The spin box's, the
/// year box's and the editable drop-down's fields take it too: Qt draws their text in a
/// `QLineEdit` (`QAbstractSpinBox::lineEdit()`, `QComboBox::lineEdit()`, doc.qt.io).
fn placed(
    ui: &egui::Ui,
    r: &ResolvedTheme,
    galley: &egui::Galley,
    top: f32,
    field: egui::Rect,
) -> Option<f32> {
    let style = r.input.text(WidgetState::NONE);
    let middle = match r.input.text_box_height.and_then(scope::length) {
        Some(high) => field.top() + (0.5 * (field.height() - high)).ceil() + 0.5 * high,
        None => field.center().y,
    };
    let ppp = ui.ctx().pixels_per_point();
    // below scale 1 under Qt's raster engine the line edit's exact halves go up the screen
    // (`RasterRule::QtRaster`, its bullet on a text's row below scale 1; kde-more.md K1068)
    let halves_up = ppp < 1.0 && r.layout.raster_rule == Some(RasterRule::QtRaster);
    let round = |v: f32| {
        if halves_up {
            (v - 0.5).ceil()
        } else {
            (v + 0.5).floor()
        }
    };
    if !galley.text().is_empty() {
        return text::on_row_by(ppp, galley, top, middle, &style, round);
    }
    let format = galley.job.sections.first()?.format.clone();
    let digit = egui::text::LayoutJob::single_section("0".to_owned(), format);
    let digit = ui.fonts_mut(|fonts| fonts.layout_job(digit));
    text::on_row_by(ppp, &digit, top, middle, &style, round)
}

/// Moves what egui's text field painted in its frame since `first` was the next shape, its text
/// and the lines of its caret and of a composed text, `down`.
fn lower(ui: &egui::Ui, first: egui::layers::ShapeIdx, down: f32) {
    each_shape(ui, first, |shape| {
        if matches!(
            shape,
            egui::Shape::Text(_) | egui::Shape::LineSegment { .. }
        ) {
            shape.translate(egui::vec2(0.0, down));
        }
    });
}

/// Cuts what `ui`'s layer holds since `first` was the next shape to the device pixels of the
/// widget at `rect`, as Qt clips a child widget's painting (rule CHILD,
/// `native_theme_egui::pixels::DeviceBox::of_widget`, kde-more.md K409), where the installed
/// theme states `layout.raster_rule` `QtRaster`: an editable combo box's frame is the whole
/// widget, its strokes clipped to the widget's device rows (K254, K413); else nothing.
pub(crate) fn cut_to_widget(ui: &egui::Ui, first: egui::layers::ShapeIdx, rect: egui::Rect) {
    use native_theme_egui::pixels::DeviceBox;
    let ctx = ui.ctx();
    let qt = ThemeAtlas::from_ctx(ctx)
        .as_ref()
        .and_then(|atlas| atlas.resolved(ctx))
        .is_some_and(|r| r.layout.raster_rule == Some(RasterRule::QtRaster));
    let device = qt
        .then(|| DeviceBox::of_widget(rect, ui.pixels_per_point()))
        .flatten()
        .and_then(DeviceBox::to_rect);
    let Some(device) = device else {
        return;
    };
    ctx.graphics_mut(|graphics| {
        let list = graphics.entry(ui.layer_id());
        for at in first.0..list.next_idx().0 {
            list.mutate_shape(egui::layers::ShapeIdx(at), |clipped| {
                clipped.clip_rect = clipped.clip_rect.intersect(device);
            });
        }
    });
}

/// The field `id` of `text`, `width` wide, with nothing at its end.
#[cfg(feature = "datepicker")]
pub(crate) fn single_line(
    ui: &mut egui::Ui,
    id: egui::Id,
    text: &mut String,
    width: f32,
) -> (egui::Response, f32) {
    let field = Field {
        id,
        width: Some(width),
        enabled: true,
        trailing: 0.0,
        bare: None,
        least: None,
        corners: None,
        escape: false,
    };
    field.show(ui, text, &[], |_, _, _| {})
}

/// egui's own frame of a field in the state of `id`'s last pass, where the theme's cannot be
/// drawn.
fn stock_frame(ui: &egui::Ui, id: egui::Id) -> egui::Frame {
    let v = ui.visuals();
    let look = match ui.ctx().read_response(id) {
        Some(response) => ui.style().interact(&response),
        None => &v.widgets.inactive,
    };
    let line = if ui.memory(|m| m.has_focus(id)) {
        v.selection.stroke
    } else {
        look.bg_stroke
    };
    egui::Frame::new()
        .inner_margin(egui::Margin::from(ui.spacing().button_padding))
        .fill(v.text_edit_bg_color())
        .corner_radius(look.corner_radius)
        .stroke(line)
}

/// Draws the frame of a field, the first rectangle egui painted in `ui`'s layer since `first` was
/// the next shape, on the continuous curve where `cornered` states it of its corners.
fn curved(ui: &egui::Ui, first: egui::layers::ShapeIdx, cornered: &PartStyle) {
    if !native_theme_egui::needs_part_box(cornered) {
        return;
    }
    let on = PixelGrid::of(ui.ctx());
    let mut found = false;
    each_shape(ui, first, |shape| {
        if found {
            return;
        }
        let egui::Shape::Rect(frame) = &*shape else {
            return;
        };
        found = true;
        if let Some(own) = part_boxes::shape(frame, cornered, on, 1.0) {
            *shape = own;
        }
    });
}

/// The lines of a field lined on some sides only, in the state `field` is in: in every state
/// where its resting lines are such, else in the focused one where that one's are; within
/// `corners` where given, else the theme's own.
fn edges(ui: &egui::Ui, field: &egui::Response, r: &ResolvedTheme, corners: Option<Corners>) {
    let by_side = |state: WidgetState| {
        let part = r.input.field(state);
        stroke_width_of(&part).is_none() && edge_strokes_of(&part).iter().any(Option::is_some)
    };
    let focused = field.enabled() && field.has_focus();
    if !by_side(WidgetState::NONE) && !(focused && by_side(WidgetState::FOCUSED)) {
        return;
    }
    let state = if !field.enabled() {
        WidgetState::DISABLED
    } else if field.has_focus() {
        WidgetState::FOCUSED
    } else if field.hovered() {
        WidgetState::HOVER
    } else {
        WidgetState::NONE
    };
    let part = reads::with_corners(r.input.field(state), corners);
    paint_edges(ui.painter(), field.rect, &part);
}

/// Whether a field of one line keeps the focus at Escape under `r`, the key passed on: where it
/// states `input.interaction` `QLineEdit` (K264, K270), `GtkEntry` (gnome-rows.md GN-23) or
/// `NsTextField` (F2I-1.7).
pub(crate) fn keeps_escape(r: &ResolvedTheme) -> bool {
    matches!(
        r.input.interaction,
        Some(
            InputInteraction::QLineEdit
                | InputInteraction::GtkEntry
                | InputInteraction::NsTextField
        )
    )
}

/// Puts the keyboard focus in the field `id` with all of `text` selected.
pub(crate) fn select_all(ctx: &egui::Context, id: egui::Id, text: &str) {
    select_text(ctx, id, text);
    ctx.memory_mut(|m| m.request_focus(id));
}

/// Selects all of `text` in the field `id`, the focus left where it is.
pub(crate) fn select_text(ctx: &egui::Context, id: egui::Id, text: &str) {
    let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
    let all = egui::text::CCursorRange::select_all_str(text);
    state.cursor.set_char_range(Some(all));
    state.store(ctx, id);
}

/// Puts the cursor of the field `id` behind all of `text`.
pub(crate) fn cursor_at_end(ctx: &egui::Context, id: egui::Id, text: &str) {
    let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
    let all = egui::text::CCursorRange::select_all_str(text);
    let end = egui::text::CCursorRange::one(all.primary);
    state.cursor.set_char_range(Some(end));
    state.store(ctx, id);
}

/// Puts the cursor of the field `id` before its text.
pub(crate) fn cursor_at_start(ctx: &egui::Context, id: egui::Id) {
    let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
    let start = egui::text::CCursorRange::one(egui::text::CCursor::default());
    state.cursor.set_char_range(Some(start));
    state.store(ctx, id);
}

/// Whether Enter left the field of `response` in this pass; the key is used.
#[cfg(feature = "datepicker")]
pub(crate) fn entered(ui: &egui::Ui, response: &egui::Response) -> bool {
    response.lost_focus()
        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter))
}
