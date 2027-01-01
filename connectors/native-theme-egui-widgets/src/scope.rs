//! What every widget does first: find the installed atlas, and open its role's scope.

use native_theme_egui::convert::clamp_length;
use native_theme_egui::egui;
use native_theme_egui::{NativeThemeUiExt as _, Role, RoleVariant, ThemeAtlas};

use crate::fade::OwnParts;

/// Run `add` in `role`'s scope: the `Disabled` variant with `Ui::disable` called inside it
/// when `enabled` is `false` or the calling `Ui` is disabled (`egui/src/ui.rs:497-502`), the
/// `Normal` one otherwise. The `Disabled` cell carries the platform's disabled colours and
/// the role's `disabled_opacity` as `disabled_alpha`, so egui fades the widget by it on top:
/// both of the platform's disabled mechanisms, one of which its data makes an identity
/// (docs/platform-facts.md §2.1.6).
pub(crate) fn open<R>(
    ui: &mut egui::Ui,
    role: Role,
    enabled: bool,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    open_selected(ui, role, false, enabled, add)
}

/// [`open`], with the `Selected` variant for an enabled control that is `selected`, the
/// checked appearance of a `Checkbox` or `RadioButton` (the connector's `RoleVariant`), and
/// `SelectedDisabled` for a disabled one that is selected.
pub(crate) fn open_selected<R>(
    ui: &mut egui::Ui,
    role: Role,
    selected: bool,
    enabled: bool,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    open_faded(ui, role, selected, enabled, None, add)
}

/// [`open_selected`], and where `ground` is given a control disabled here is faded as one
/// widget over its colour, but for the parts it names ([`crate::fade::fade_others`]), instead of
/// by `Ui::disable` alone, and one whose calling `Ui` is disabled is faded as one by that `Ui`'s
/// `disabled_alpha`, the fade egui gave its painter taken back ([`crate::fade::outer_fade`]).
pub(crate) fn open_faded<R>(
    ui: &mut egui::Ui,
    role: Role,
    selected: bool,
    enabled: bool,
    ground: Option<(egui::Color32, OwnParts)>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    open_faded_with(ui, role, selected, enabled, ground, |_, _| {}, add)
}

/// [`open_faded`], with `prepare` given the scope before it is faded, and whether the control
/// is disabled (here or by its calling `Ui`): what a widget lays over its cell is faded with it.
pub(crate) fn open_faded_with<R>(
    ui: &mut egui::Ui,
    role: Role,
    selected: bool,
    enabled: bool,
    ground: Option<(egui::Color32, OwnParts)>,
    prepare: impl FnOnce(&mut egui::Ui, bool),
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    in_row(ui, Room::Row, |ui| {
        let shown = scoped(ui, role, (selected, enabled), ground, prepare, add);
        (shown.inner, shown.response.rect.width())
    })
}

/// [`open`] for a widget that fills the room left on its line, at least its least width, which
/// `add` hands back with what it returns: in a wrapping row its scope is laid in that room and
/// wrapped by that width ([`Room::Line`]), as egui wraps its `ProgressBar`, which takes the room
/// left on the line, at least 96 points.
pub(crate) fn open_in_line<R>(
    ui: &mut egui::Ui,
    role: Role,
    enabled: bool,
    add: impl FnOnce(&mut egui::Ui) -> (R, f32),
) -> R {
    in_row(ui, Room::Line, |ui| {
        scoped(ui, role, (false, enabled), None, |_, _| {}, add).inner
    })
}

/// [`open`] for a widget laid in the room left on its line and never wrapped before, as
/// egui_extras lays its table: in a child of the room `Ui::available_rect_before_wrap` leaves,
/// allocated after (`egui_extras-0.38.0/src/table.rs`, `new_table_ui`), as a scope is.
#[cfg(feature = "tables")]
pub(crate) fn open_where_it_stands<R>(
    ui: &mut egui::Ui,
    role: Role,
    enabled: bool,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    scoped(ui, role, (false, enabled), None, |_, _| {}, add).inner
}

/// `role`'s scope as [`open_faded_with`] opens it, `add` run in it, laid where the cursor stands.
fn scoped<R>(
    ui: &mut egui::Ui,
    role: Role,
    (selected, enabled): (bool, bool),
    ground: Option<(egui::Color32, OwnParts)>,
    prepare: impl FnOnce(&mut egui::Ui, bool),
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    // A disabled calling `Ui` has faded its painter already, and `Ui::disable` multiplies the
    // opacity again on every call (`egui/src/ui.rs:497-502`), so only an enabled one is
    // disabled here.
    let outer = ui.is_enabled();
    let under = crate::fade::outer_fade(ui);
    let variant = match (enabled && outer, selected) {
        (false, true) => RoleVariant::SelectedDisabled,
        (false, false) => RoleVariant::Disabled,
        (true, true) => RoleVariant::Selected,
        (true, false) => RoleVariant::Normal,
    };
    ui.native_scope(role, variant, |ui| {
        prepare(ui, !(enabled && outer));
        if !enabled && outer {
            match ground {
                Some((ground, own)) => crate::fade::fade_others(ui, ground, own),
                None => ui.disable(),
            }
        } else if let (Some(ground), Some(under)) = (ground, under) {
            crate::fade::fade_as_one_under(ui, ground, under);
        }
        add(ui)
    })
}

/// The room a scope or margin box is laid in, in a wrapping row: the room its egui counterpart
/// measures in, added to the row itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Room {
    /// The row's whole width from the cursor, mirrored right to left: what `Ui::available_size`
    /// gives in a wrapping row (`egui-0.38.0/src/layout.rs`, `Layout::available_size`), which
    /// egui's widgets sized by their content measure in (`Button` and `Checkbox` by their
    /// atoms, `TextEdit` by `Ui::available_width`). A text is then wrapped to the row, never to
    /// what the line leaves, and a widget that does not fit beside what the line holds starts
    /// the next one ([`wrap_before`]).
    Row,
    /// The room left on the line, `Ui::available_rect_before_wrap`, for a widget that fills it:
    /// the width kept is its least, which does not hang on that room, so a line that has room
    /// for it keeps it whatever line it stood on in the pass before (egui's `ProgressBar`, which
    /// takes that room, at least 96 points, and starts the next line where those do not fit).
    Line,
}

/// `add`, which hands back what it returns and its width, laid at the cursor: in a row that
/// wraps, after [`wrap_before`], in `room`, and allocated in the row after; its width (in
/// [`Room::Line`] its least) kept for the next pass, and a pass that finds it another width than
/// the last one (the first, one after its label or font changed, or one whose key another widget
/// held) discarded, so the pass shown wraps by that width. Elsewhere `add` alone.
pub(crate) fn in_row<R>(
    ui: &mut egui::Ui,
    room: Room,
    add: impl FnOnce(&mut egui::Ui) -> (R, f32),
) -> R {
    let Some(wrap) = wrap_before(ui) else {
        return add(ui).0;
    };
    let (inner, width) = match room {
        Room::Row => {
            let rect = row_room(ui);
            ui.scope_builder(egui::UiBuilder::new().max_rect(rect), add)
                .inner
        }
        Room::Line => add(ui),
    };
    let before = ui.ctx().data(|d| d.get_temp::<f32>(wrap));
    if before != Some(width) {
        ui.ctx().data_mut(|d| d.insert_temp(wrap, width));
        ui.ctx()
            .request_discard("a widget is wrapped in a row by its width");
    }
    inner
}

/// The room [`Room::Row`] lays a scope in, in the wrapping row `ui`: the row's whole width from
/// the cursor, mirrored right to left, where that width is finite; the room left on the line
/// where it is not (a `Ui` given an infinite `set_max_width`), so that no edge is infinite less
/// infinite.
#[doc(hidden)]
pub fn row_room(ui: &egui::Ui) -> egui::Rect {
    let row = ui.max_rect().width();
    let mut rect = ui.available_rect_before_wrap();
    if !row.is_finite() {
        return rect;
    }
    if ui.layout().main_dir == egui::Direction::RightToLeft {
        rect.min.x = rect.max.x - row;
    } else {
        rect.max.x = rect.min.x + row;
    }
    rect
}

/// In a row that wraps (`Ui::horizontal_wrapped`, or a right-to-left layout with `main_wrap`),
/// starts a new line before the scope (or margin box, `button::in_margin`) that comes next where
/// the width it took in the last pass no longer fits beside what the line holds, as egui wraps a
/// widget it allocates itself: a scope is laid out at the cursor and allocated after
/// (`egui-0.38.0/src/ui.rs`, `Ui::scope_dyn`), so it never wraps by itself. The key its width is
/// kept under ([`in_row`]); `None` in a layout that is no
/// wrapping row, a column that wraps (top-down or bottom-up) among them, which is left as egui
/// lays it. A first pass, with no width yet, lays the line out as it comes.
fn wrap_before(ui: &mut egui::Ui) -> Option<egui::Id> {
    let layout = *ui.layout();
    if !layout.main_wrap || !layout.is_horizontal() {
        return None;
    }
    let key = ui.next_auto_id().with("native_theme_egui_widgets::wrap");
    let width = ui.ctx().data(|d| d.get_temp::<f32>(key));
    let room = ui.max_rect();
    let slack = 0.5 / ui.pixels_per_point();
    // the room the line holds before the cursor, and whether the scope runs past the line's end
    let (begun, past) = match width {
        Some(width) if layout.main_dir == egui::Direction::RightToLeft => {
            let at = ui.cursor().right();
            (at < room.right() - 0.5, at - width < room.left() - slack)
        }
        Some(width) => {
            let at = ui.cursor().left();
            (at > room.left() + 0.5, at + width > room.right() + slack)
        }
        None => (false, false),
    };
    if begun && past {
        // the next line as high as this one, `item_spacing.y` under it (`Layout::end_row`),
        // inside the row's room: a scope takes the room between the line's top and the room's
        // bottom (`Layout::available_from_cursor_max_rect`), which would lift what it holds
        let height = ui.cursor().height();
        ui.end_row();
        ui.set_row_height(height);
        let bottom = ui.cursor().bottom();
        ui.expand_to_include_y(bottom);
    }
    Some(key)
}

/// The room the frame of an egui button in `style` takes in the look `look`: `ButtonStyle`'s frame
/// (`egui-0.38.0/src/theme/default_style.rs`, `StyleProvider<ButtonStyle>`), `button_padding`
/// with that look's stroke and expansion applied without a layout shift, whose total margin is
/// not `button_padding` where the stroke's width is fractional; none where `button_frame` is off.
pub(crate) fn button_margin(
    style: &egui::Style,
    look: &egui::style::WidgetVisuals,
) -> egui::epaint::MarginF32 {
    if style.visuals.button_frame {
        egui::Frame {
            inner_margin: egui::Margin::from(style.spacing.button_padding),
            ..Default::default()
        }
        .apply_stroke_and_expansion_without_layout_shift(look.bg_stroke, look.expansion)
    } else {
        egui::Frame::new()
    }
    .total_margin()
}

/// A length a painted widget's geometry is built from: `None` where the theme's value is not
/// finite, which sends the widget to egui's own counterpart, since no egui sink holds that
/// geometry; else the value through `clamp_length`.
pub(crate) fn length(v: f32) -> Option<f32> {
    v.is_finite().then(|| clamp_length(v))
}

/// Whether the crate's own views fade their content at an edge it goes on past, as egui's scroll
/// areas do by themselves: where the theme states `layout.scroll_edge_fade`, or no atlas is
/// installed.
fn fades_edges(ctx: &egui::Context) -> bool {
    let atlas = ThemeAtlas::from_ctx(ctx);
    let theme = atlas.as_ref().and_then(|atlas| atlas.resolved(ctx));
    theme.is_none_or(|r| r.layout.scroll_edge_fade == Some(true))
}

/// Turns egui's fade off in `ui`, which a view of this crate is laid in next, where the theme
/// does not state it ([`fades_edges`]); hands back the fade `ui` had, for what the application
/// lays in the view or after it.
pub(crate) fn stated_edge_fade(ui: &mut egui::Ui) -> egui::style::ScrollFadeStyle {
    let own = ui.spacing().scroll.fade;
    if !fades_edges(ui.ctx()) {
        ui.spacing_mut().scroll.fade.strength = 0.0;
    }
    own
}

/// [`stated_edge_fade`] for a popup egui lays itself: `modifier`, the popup's style, with the
/// fade off where the theme does not state it.
pub(crate) fn with_stated_edge_fade(
    ctx: &egui::Context,
    modifier: egui::style::StyleModifier,
) -> egui::style::StyleModifier {
    if fades_edges(ctx) {
        return modifier;
    }
    egui::style::StyleModifier::new(move |style| {
        modifier.apply(style);
        style.spacing.scroll.fade.strength = 0.0;
    })
}

#[cfg(test)]
mod tests {
    use super::length;

    #[test]
    fn a_length_that_is_not_finite_is_none() {
        assert_eq!(length(f32::NAN), None);
        assert_eq!(length(f32::INFINITY), None);
        assert_eq!(length(f32::NEG_INFINITY), None);
        assert_eq!(length(-0.0), Some(0.0));
        assert_eq!(length(-3.0), Some(0.0));
        assert_eq!(length(18.0), Some(18.0));
    }
}
