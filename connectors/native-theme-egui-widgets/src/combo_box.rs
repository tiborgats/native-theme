//! [`ComboBox`]: egui's own drop-down, as tall as its text and padding make it.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{ResolvedTheme as NtResolvedTheme, WidgetState};
use native_theme_egui::{Role, RoleVariant, ThemeAtlas};
use native_theme_egui::{padding_of, stroke_width_of};

use crate::marks::{self, Arrow};
use crate::parts::Parts;
use crate::scope;

/// A drop-down: egui's own `ComboBox` in the `Role::ComboBox` scope, sized to
/// its text and theme padding (`combo_box`).
///
/// **Tier W.** Wraps `egui::ComboBox` in the `Role::ComboBox` scope (which
/// carries the theme's fill, hover fill, open fill/border, font, border,
/// padding, minimum height, and arrow geometry) and styles its popup with that
/// role, adding two adjustments:
///
/// * **Open chevron arrow.** KDE, GNOME, and Windows draw a stroked chevron
///   (`docs/platform-facts.md` §2.24) where egui fills a triangle; this widget
///   paints the theme's arrow (`marks.arrow`, [`crate::marks::shape`]) in a
///   square of `combo_box.chevron(NONE)`'s size at its stroke width where the
///   theme states one, else a chevron over the rectangle egui's triangle
///   spans, in the interaction state's `fg_stroke`. egui makes the arrow's box square and the
///   content as tall as the taller of the text and that box, so where the
///   theme's arrow size is taller than the selected text's line, the box is
///   that line's height and the spacing before it grows by the difference: the
///   arrow's column keeps its stated width, the drop-down its text's height, and
///   the chevron is painted at the stated size.
/// * **Theme side padding.** egui pads its button by one `button_padding.x` on
///   both sides; here the text starts `combo_box.field(NONE)`'s left padding
///   inside the border, and where the field's right padding and
///   `combo_box.arrow_area_width` are stated, the chevron is centred in a
///   column that wide, ending that padding inside the border.
///
/// Layout, interaction, popup management, keyboard handling, and accessibility
/// (`Role::ComboBox`) are handled by egui. Show it with [`ComboBox::show_ui`].
///
/// `.enabled(false)` (or a disabled calling `Ui`) enters the role's `Disabled`
/// scope and fades the control by `combo_box.disabled_opacity`.
///
/// With no atlas installed, it behaves identically to `egui::ComboBox`.
#[must_use = "You should call .show_ui()"]
pub struct ComboBox {
    id_salt: egui::IdSalt,
    selected_text: egui::WidgetText,
    width: Option<f32>,
    popup_style: Option<egui::style::StyleModifier>,
    enabled: bool,
    truncate: bool,
}

impl ComboBox {
    /// A drop-down whose state egui keeps under `id_salt`, as `egui::ComboBox::from_id_salt`.
    pub fn from_id_salt(id_salt: impl egui::AsIdSalt) -> Self {
        Self {
            id_salt: egui::IdSalt::new(id_salt),
            selected_text: egui::WidgetText::default(),
            width: None,
            popup_style: None,
            enabled: true,
            truncate: false,
        }
    }

    /// The text shown in the drop-down, the selected row's.
    pub fn selected_text(mut self, text: impl Into<egui::WidgetText>) -> Self {
        self.selected_text = text.into();
        self
    }

    /// The drop-down's minimum width, as `egui::ComboBox::width`.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The popup's style, in place of the combo-box role's, as `egui::ComboBox::popup_style`.
    pub fn popup_style(mut self, style: egui::style::StyleModifier) -> Self {
        self.popup_style = Some(style);
        self
    }

    /// `false` shows the platform's disabled drop-down, its disabled colours faded by its
    /// `disabled_opacity`, and opens no popup.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// The selected text cut to the room the drop-down has, its end an ellipsis, as
    /// `egui::ComboBox::truncate`. Without it egui lays the text out in the wrap mode of the `Ui`
    /// the drop-down is in (`egui-0.37.0/src/containers/combo_box.rs:365`): a vertical `Ui`
    /// wraps it, so a text longer than the room is broken into rows and the drop-down grows
    /// taller, and a horizontal `Ui` that does not wrap extends it on one line and widens the
    /// drop-down to it (`egui-0.37.0/src/ui.rs:615-632`).
    /// As egui's, the cut text shows no tooltip: a caller that needs the whole text shows it
    /// elsewhere, as the showcase's drop-down rows do on hover.
    pub fn truncate(mut self) -> Self {
        self.truncate = true;
        self
    }

    /// Show the drop-down, `contents` filling its popup while it is open; as
    /// `egui::ComboBox::show_ui`, `inner` is `None` while it is closed.
    pub fn show_ui<R>(
        self,
        ui: &mut egui::Ui,
        contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<Option<R>> {
        let ComboBox {
            id_salt,
            selected_text,
            width,
            popup_style,
            enabled,
            truncate,
        } = self;
        let Some(atlas) = ThemeAtlas::from_ctx(ui.ctx()) else {
            let mut combo = egui::ComboBox::from_id_salt(id_salt).selected_text(selected_text);
            if let Some(width) = width {
                combo = combo.width(width);
            }
            if truncate {
                combo = combo.truncate();
            }
            if let Some(style) = popup_style {
                combo = combo.popup_style(style);
            }
            return if enabled {
                combo.show_ui(ui, contents)
            } else {
                ui.add_enabled_ui(false, |ui| combo.show_ui(ui, contents))
                    .inner
            };
        };
        let variant = if enabled && ui.is_enabled() {
            RoleVariant::Normal
        } else {
            RoleVariant::Disabled
        };
        let popup_style =
            popup_style.or_else(|| native_theme_egui::role_modifier(ui, Role::ComboBox, variant));
        // Where the border's stated width is not finite, egui's own padding and arrow place
        // stand.
        let sides = atlas.resolved(ui.ctx()).and_then(Sides::of);
        let mark = atlas
            .resolved(ui.ctx())
            .map(|r| Arrow::of(r, &r.combo_box.chevron(WidgetState::NONE)));
        scope::open(ui, Role::ComboBox, enabled, |ui| {
            // The border's width: the stated one, else the scope's resting outline's, the one
            // egui draws.
            let border = sides
                .and_then(|s| s.border)
                .unwrap_or(ui.visuals().widgets.inactive.bg_stroke.width);
            // The text `combo_box.field(NONE)`'s left padding inside the border: egui pads its
            // button by one `button_padding.x` on both sides (`combo_box_dyn`), which the scope
            // holds as the pair's single value.
            if let Some(left) = sides.and_then(|s| s.left) {
                ui.spacing_mut().button_padding.x = left + border;
            }
            // The font egui draws the selected text in: `ButtonStyle`'s, the scope's
            // `override_font_id`, else Body (`egui-0.37.0/src/theme/default_style.rs`,
            // `StyleProvider<ButtonStyle>`), which `AtomLayoutStyle::apply` puts in place of the
            // `TextStyle::Button` fallback `combo_box_dyn` sets
            // (`egui-0.37.0/src/widget_style/mod.rs`).
            let font = ui
                .style()
                .override_font_id
                .clone()
                .unwrap_or_else(|| egui::TextStyle::Body.resolve(ui.style()));
            let text_size = selected_text
                .clone()
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Extend),
                    f32::INFINITY,
                    font.clone(),
                )
                .size();
            let line = text_size.y;
            // The room the frame takes, as egui lays the button out by it
            // (`egui-0.37.0/src/atomics/container_atom.rs`, `ContainerAtom::measure` and
            // `SizedContainerAtom::paint_at`): `ButtonStyle`'s frame
            // (`egui-0.38.0/src/theme/default_style.rs:32-111`,`StyleProvider<ButtonStyle>`),
            // in the look egui chooses for this pass, the open one while the popup is open, else
            // that of the state the drop-down's last response left
            // (`egui-0.38.0/src/containers/combo_box.rs:368-373`, `egui-0.38.0/src/theme/mod.rs:26-48`):
            // `button_padding` with that look's stroke and expansion applied without a layout
            // shift, whose total margin is not `button_padding` where the stroke's width is
            // fractional; none where `button_frame` is off, as no class of this drop-down asks
            // for a frame.
            // egui's id of the button: `from_id_salt` takes the salt it is given as the source
            // of one of its own (`IdSalt::new`, `egui-0.38.0/src/id_salt.rs`), which
            // `show_ui_dyn` makes persistent (`egui-0.38.0/src/containers/combo_box.rs:262`).
            let button_id = ui.make_persistent_id(egui::IdSalt::new(id_salt));
            let look = if egui::ComboBox::is_open(ui.ctx(), button_id) {
                ui.visuals().widgets.open
            } else if let Some(last) = ui.ctx().read_response(button_id) {
                *ui.visuals().widgets.state(last.widget_state())
            } else {
                ui.visuals().widgets.inactive
            };
            let margin = if ui.visuals().button_frame {
                egui::Frame {
                    inner_margin: egui::Margin::from(ui.spacing().button_padding),
                    ..Default::default()
                }
                .apply_stroke_and_expansion_without_layout_shift(look.bg_stroke, look.expansion)
            } else {
                egui::Frame::new()
            }
            .total_margin();
            let arrow = ui.spacing().icon_width;
            let mut combo =
                egui::ComboBox::from_id_salt(id_salt).selected_text(selected_text.clone());
            if let Some(style) = popup_style {
                combo = combo.popup_style(style);
            }
            if let Some(width) = width {
                combo = combo.width(width);
            }
            let grow = if line.is_finite() && line < arrow {
                let spacing = ui.spacing_mut();
                spacing.icon_spacing += arrow - line;
                spacing.icon_width = line;
                arrow - line
            } else {
                0.0
            };
            // The text as egui lays it out: in the drop-down's wrap mode, the `Ui`'s unless it is
            // truncated (`egui-0.37.0/src/containers/combo_box.rs:365`), in the room egui gives
            // the drop-down's content — the `Ui`'s available size, at least the drop-down's
            // minimum width, `width` or else `spacing.combo_width` (`combo_box_dyn`), less the
            // frame (`egui-0.37.0/src/atomics/container_atom.rs`, `ContainerAtom::measure`) —
            // less the arrow's box and the spacing before it. A truncated text is one line, as
            // tall as the whole one, cut to that room; a wrapped one is broken into rows there.
            let wrap_mode = if truncate {
                combo = combo.truncate();
                egui::TextWrapMode::Truncate
            } else {
                ui.wrap_mode()
            };
            let spacing = ui.spacing();
            let room = ui
                .available_width()
                .max(width.unwrap_or(spacing.combo_width))
                - margin.sum().x
                - spacing.icon_spacing
                - spacing.icon_width;
            let arrow_side = spacing.icon_width;
            let text_size = selected_text
                .into_galley(ui, Some(wrap_mode), room, font)
                .size();
            let arrow_box = std::rc::Rc::new(std::cell::Cell::new(None));
            let painted = std::rc::Rc::clone(&arrow_box);
            combo = combo.icon(move |ui, rect, visuals, _open| {
                let centre = sides.and_then(|s| s.column_centre(rect, margin.right, border));
                let place = paint_chevron(ui, rect, visuals, grow, (centre, mark.as_ref()));
                painted.set(Some(place));
            });
            let vertical = ui.layout().vertical_align();
            let out = combo.show_ui(ui, contents);
            // egui paints the selected text and the arrow's box as one block inside the
            // frame's total margin, the arrow growing to fill the row, so the text starts flush
            // left; the block, as tall as the taller of the two, is placed by the `Ui` layout's
            // `align2`, and the text is centred in its cell the block's height
            // (`egui-0.37.0/src/atomics/container_atom.rs`, `SizedContainerAtom::paint_at`).
            let button = out.response.rect;
            let inner = egui::Rect::from_min_max(
                egui::pos2(button.left() + margin.left, button.top() + margin.top),
                egui::pos2(
                    button.right() - margin.right,
                    button.bottom() - margin.bottom,
                ),
            );
            let block = egui::Align2([egui::Align::Min, vertical]).align_size_within_rect(
                egui::vec2(inner.width(), text_size.y.max(arrow_side)),
                inner,
            );
            let mut parts = Parts::default();
            parts.push(
                "text",
                egui::Rect::from_min_size(
                    egui::pos2(inner.left(), block.center().y - 0.5 * text_size.y),
                    text_size,
                ),
            );
            if let Some(arrow) = arrow_box.get() {
                parts.push("arrow", arrow);
            }
            parts.store(ui.ctx(), out.response.id);
            out
        })
    }
}

/// The drop-down's stated sides, from `combo_box`: its field's padding left and right, its
/// border's width, and its arrow column's width (`arrow_area_width`), each `None` where the
/// theme states none and egui's own stays (the border's, the scope's resting outline's width).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sides {
    pub(crate) left: Option<f32>,
    pub(crate) right: Option<f32>,
    pub(crate) border: Option<f32>,
    pub(crate) column: Option<f32>,
}

impl Sides {
    /// The sides of a drop-down of a 0.8.0 theme: `combo_box.field(NONE)`'s left and right
    /// padding and its stroke's width (none for a stroke stated as none), and
    /// `combo_box.arrow_area_width`, each where stated and finite; a stroke unstated, or stated
    /// per side and not reduced (`Stroke::prevailing`), keeps egui's width. `None` where the
    /// field's stated stroke width is not finite.
    pub(crate) fn of(r: &NtResolvedTheme) -> Option<Self> {
        let c = &r.combo_box;
        let field = c.field(WidgetState::NONE);
        let [_, right, _, left] = padding_of(&field);
        let border = match stroke_width_of(&field) {
            Some(width) => Some(scope::length(width)?),
            None => None,
        };
        Some(Self {
            left: left.and_then(scope::length),
            right: right.and_then(scope::length),
            border,
            column: c.arrow_area_width.and_then(scope::length),
        })
    }

    /// Where the arrow's column is centred: the column `arrow_area_width` wide, at the button's
    /// right edge inside its border and the field's right padding — Breeze centres its arrow in
    /// its `MenuButton_IndicatorWidth` column (`docs/platform-facts.md` §2.24). `icon` is the
    /// box egui hands the icon, flush right in the content, which ends `margin` (the frame's
    /// total right margin) inside the button's edge (`combo_box_dyn`), and `border` the border's
    /// width. `None` where the theme states no right padding or column: egui's own place stands.
    fn column_centre(self, icon: egui::Rect, margin: f32, border: f32) -> Option<f32> {
        let (right, column) = (self.right?, self.column?);
        Some(icon.right() + margin - border - right - 0.5 * column)
    }
}

/// An open arrow in egui's arrow box (`egui/src/containers/combo_box.rs:472-486`, the box of
/// its `paint_default_icon`) of the stated arrow size, stroked in the state's `fg_stroke`:
/// the glyph KDE, GNOME and Windows draw (`docs/platform-facts.md` §2.24, `arrow_icon_size`),
/// where egui fills a triangle. The theme's `marks.arrow` in a square of
/// `combo_box.chevron(NONE)`'s size at its stroke width where it states one ([`Arrow`]), else
/// the crate's chevron across the box ([`marks::chevron`]). `rect` is the box egui hands the
/// icon, `grow` shorter than that size, so the box it stood for is `grow` wider and taller,
/// sharing its right edge and centre line — or, where the theme places the arrow's column
/// (`Sides::column_centre`), centred in that column. Returns that box, the arrow's `Parts`
/// rectangle.
fn paint_chevron(
    ui: &egui::Ui,
    rect: egui::Rect,
    visuals: &egui::style::WidgetVisuals,
    grow: f32,
    (column_centre, arrow): (Option<f32>, Option<&Arrow>),
) -> egui::Rect {
    let side = egui::vec2(rect.width() + grow, rect.height() + grow);
    let centre = egui::pos2(
        column_centre.unwrap_or(rect.right() - 0.5 * side.x),
        rect.center().y,
    );
    let place = egui::Rect::from_center_size(centre, side);
    ui.painter().add(match arrow {
        Some(arrow) => arrow.shape(ui.ctx(), place, 0.0, visuals.fg_stroke),
        None => marks::chevron(place, 0.0, visuals.fg_stroke),
    });
    place
}
