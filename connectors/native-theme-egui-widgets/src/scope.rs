//! What every widget does first: find the installed atlas, and open its role's scope.

use native_theme_egui::convert::clamp_length;
use native_theme_egui::egui;
use native_theme_egui::{NativeThemeUiExt as _, Role, RoleVariant};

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
/// widget over it ([`crate::fade::fade_as_one`]) instead of by `Ui::disable` alone, and one
/// whose calling `Ui` is disabled is faded as one by that `Ui`'s `disabled_alpha`, the fade
/// egui gave its painter taken back ([`crate::fade::outer_fade`]).
pub(crate) fn open_faded<R>(
    ui: &mut egui::Ui,
    role: Role,
    selected: bool,
    enabled: bool,
    ground: Option<egui::Color32>,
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
    ground: Option<egui::Color32>,
    prepare: impl FnOnce(&mut egui::Ui, bool),
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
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
    let wrap = wrap_before(ui);
    let shown = ui.native_scope(role, variant, |ui| {
        prepare(ui, !(enabled && outer));
        if !enabled && outer {
            match ground {
                Some(ground) => crate::fade::fade_as_one(ui, ground),
                None => ui.disable(),
            }
        } else if let (Some(ground), Some(under)) = (ground, under) {
            crate::fade::fade_as_one_under(ui, ground, under);
        }
        add(ui)
    });
    if let Some(wrap) = wrap {
        let width = shown.response.rect.width();
        ui.ctx().data_mut(|d| d.insert_temp(wrap, width));
    }
    shown.inner
}

/// In a row that wraps (`Ui::horizontal_wrapped`, or a right-to-left layout with `main_wrap`),
/// starts a new line before the scope (or margin box, `button::in_margin`) that comes next where
/// the width it took in the last pass no longer fits beside what the line holds, as egui wraps a
/// widget it allocates itself: a scope is laid out at the cursor and allocated after
/// (`egui-0.38.0/src/ui.rs`, `Ui::scope_dyn`), so it never wraps by itself. The key its width is
/// kept under; `None` in a layout that is no
/// wrapping row, a column that wraps (top-down or bottom-up) among them, which is left as egui
/// lays it. A first pass, with no width yet, lays the line out as it comes.
pub(crate) fn wrap_before(ui: &mut egui::Ui) -> Option<egui::Id> {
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
