//! [`ComboBox`]: egui's own drop-down, as tall as its text and padding make it.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    ComboBoxInteraction, Direction, PartStated, PopupPlacement, ResolvedTheme as NtResolvedTheme,
    TextStyle, WidgetState,
};
use native_theme_egui::{Note, Role, RoleVariant, ScrollBars, ThemeAtlas};
use native_theme_egui::{padding_of, register_popup, stroke_color_over, stroke_width_of};

use crate::marks::{self, Arrow};
use crate::parts::Parts;
use crate::{
    button, fade, keys, layers, look as pass, motion, part_boxes, popups, reads, scope,
    small_parts, text,
};

mod bars;
mod check;
mod color;
mod edit;
mod gtk;
mod icon;
mod items;
mod list_place;
mod pop_up;
mod win_ui;

pub use color::{color_row, color_text_row};
pub use edit::Edited;
pub use items::Item;

use pop_up::PopUp;

/// The states egui draws the drop-down's button in its active entry in (`Response::widget_state`).
const ACTIVE: WidgetState = WidgetState::PRESSED
    .union(WidgetState::FOCUSED)
    .union(WidgetState::FOCUS_VISIBLE);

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
///   spans, in the colour `combo_box.chevron` states for the interaction state, else in that
///   state's `fg_stroke`. egui makes the arrow's box square and the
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
/// * **Room round the frame.** Where `combo_box.field(NONE)` states a margin, the frame is laid
///   that far inside the room the drop-down takes, as Breeze draws a plain box's frame 1 inside
///   its widget (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K250, K254).
///
/// Its fill and line change from one state to another by the fades
/// `combo_box.field` states, else over its `transition`; with neither, at once.
///
/// Layout, interaction, popup management, keyboard handling, and accessibility
/// (`Role::ComboBox`) are handled by egui. Show it with [`ComboBox::show_ui`], a list of texts
/// with [`ComboBox::show_index`], which has `QComboBox`'s keys where the theme states
/// `combo_box.interaction` `QComboBox`, and one whose text can be typed with
/// [`ComboBox::show_editable`]. Where the theme states that, the open list has one current row
/// the pointer and the keys share (K132), and Space, Alt+Down and F4 open the focused, closed
/// drop-down (K185); where it states none, the keys and the rows' highlight are egui's.
///
/// Under `NsPopUpButton` the press opens the list, and of the closed drop-down's keys Down, with
/// Option too, and Space do (MENUS-5.1, F2I-5.1); the list has one current row too. Under
/// `GtkDropDown` Space and Enter open the closed one and Up and Down move the focus, as egui's do
/// (GN-86.1). Under `WinUiComboBox` Enter, Space, F4, Alt+Down and Alt+Up open it (windows.md
/// E56), and the last three close the open list, as Tab does, which goes on (E103).
///
/// Under these three the open list has the keyboard alone: a key its model does not read does
/// nothing, only Ctrl or Cmd with a letter goes on to the application, and Escape closes the list
/// and nothing round it (GN-86.4). The rows [`ComboBox::show_ui`] does not know are the
/// application's: there the arrows, Enter and Space are egui's.
///
/// Where the theme states `button.takes_tab` `false` Tab goes past a drop-down that is no text
/// field, and its closed list leaves it no focus.
///
/// `.enabled(false)` (or a disabled calling `Ui`) enters the role's `Disabled`
/// scope and fades the control by `combo_box.disabled_opacity`.
///
/// With no atlas installed, it behaves identically to `egui::ComboBox`.
#[must_use = "You should call .show_ui(), .show_index() or .show_editable()"]
pub struct ComboBox {
    id_salt: egui::IdSalt,
    selected_text: egui::WidgetText,
    /// The icon before the selected text, and its square's side.
    selected_image: Option<(egui::Image<'static>, f32)>,
    selected_color: Option<egui::Color32>,
    /// The list is one of colours.
    colors: bool,
    width: Option<f32>,
    popup_style: Option<egui::style::StyleModifier>,
    enabled: bool,
    truncate: bool,
    /// The texts of its rows, where it knows them.
    rows: Vec<String>,
}

/// What a closed drop-down shows: the colour where there is one, else the text.
struct Shown {
    text: egui::WidgetText,
    color: Option<egui::Color32>,
}

impl ComboBox {
    /// A drop-down whose state egui keeps under `id_salt`, as `egui::ComboBox::from_id_salt`.
    pub fn from_id_salt(id_salt: impl egui::AsIdSalt) -> Self {
        Self {
            id_salt: egui::IdSalt::new(id_salt),
            selected_text: egui::WidgetText::default(),
            selected_image: None,
            selected_color: None,
            colors: false,
            width: None,
            popup_style: None,
            enabled: true,
            truncate: false,
            rows: Vec::new(),
        }
    }

    /// The text shown in the drop-down, the selected row's; an icon before it is
    /// [`Self::selected_image`].
    pub fn selected_text(mut self, text: impl Into<egui::WidgetText>) -> Self {
        self.selected_text = text.into();
        self
    }

    /// An icon shown before the selected text, `side` points square, as a `QComboBox` shows its
    /// current item's icon, egui's `icon_spacing` between them. The icon's size is the
    /// application's (KDE's default the small icon size, 16). An icon that is no square, an SF
    /// Symbol's raster, stands in its own shape in the middle of that square, so the drop-down
    /// and its text are where they are with a square one. The drop-down is at least as tall
    /// as `combo_box.height_for` makes a field whose content is the taller of the label's line
    /// and the icon (kde-more.md K314): under kde-breeze 36 with a 22 px icon at 9 to 12 pt, and
    /// a 16 px one changes nothing. In a disabled drop-down it is dimmed as a disabled row's in
    /// the list ([`row`]), at the opacity `combo_box.item_icon(DISABLED)`, else
    /// `list.item_icon(DISABLED)`, states, else by the fade; the
    /// greys of its picture (kde-more.md K224) are the caller's to give
    /// (`native_theme::icons::gray_icon`). With no atlas installed it is egui's own atom of that
    /// square before the text.
    pub fn selected_image(mut self, image: impl Into<egui::Image<'static>>, side: f32) -> Self {
        let image = image.into().fit_to_exact_size(egui::Vec2::splat(side));
        self.selected_image = Some((image, side));
        self
    }

    /// A drop-down of colours, as `KColorCombo`: the colour shown in place of the text, one in no
    /// row of the list too; with `None` the text is shown. The colour is a box in the label's room
    /// at `combo_box.swatch`'s insets and corners, all of it and square where the theme states no
    /// swatch. Its rows are [`color_row`] and [`color_text_row`], and the list is as high as the
    /// swatch's `max_rows` of them.
    pub fn selected_color(mut self, color: impl Into<Option<egui::Color32>>) -> Self {
        self.selected_color = color.into();
        self.colors = true;
        self
    }

    /// The drop-down's minimum width, as `egui::ComboBox::width`. Unless set, it is wide enough
    /// for the widest of its rows where it knows them ([`Self::show_index`],
    /// [`Self::show_editable`]), but no wider than the `Ui`, and at least egui's
    /// `Spacing::combo_width`. Where the theme states a margin round the frame
    /// (`combo_box.field(NONE).margin`), the width is the frame's, laid that far inside the room
    /// it takes; where the frame and the margin would not fit in the `Ui`, the frame narrows by the
    /// part of the margin that does not fit, up to all of it, so the drop-down takes no more than
    /// the `Ui`'s width, or than the width where that is wider than the `Ui`.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The popup's style, as `egui::ComboBox::popup_style`, in place of the one the open list
    /// takes by itself, [`list_role`]'s: `Role::ComboBoxList`'s where the theme states
    /// `combo_box.list` or `combo_box.item`, else the drop-down's own, `Role::ComboBox`'s.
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
        let keys = |ui: &egui::Ui, id: egui::Id| {
            if PopUp::in_ctx(ui.ctx()) == Some(PopUp::WinUi) {
                win_ui::closes(ui.ctx(), id);
            }
            None
        };
        self.drop_down(ui, keys, contents)
    }

    /// [`Self::show_ui`], an enabled drop-down of an atlas reading its `keys` first: they are
    /// given the button's id, may open or close its list, and answer the text it then shows.
    fn drop_down<R>(
        self,
        ui: &mut egui::Ui,
        keys: impl FnOnce(&egui::Ui, egui::Id) -> Option<Shown>,
        contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<Option<R>> {
        let ComboBox {
            id_salt,
            selected_text,
            selected_image,
            selected_color,
            colors,
            width,
            popup_style,
            enabled,
            truncate,
            rows,
        } = self;
        let Some(atlas) = ThemeAtlas::from_ctx(ui.ctx()) else {
            let mut combo = egui::ComboBox::from_id_salt(id_salt);
            if selected_color.is_none() {
                combo = match selected_image {
                    Some((image, side)) => {
                        combo.selected_text((button::in_icon_square(image, side), selected_text))
                    }
                    None => combo.selected_text(selected_text),
                };
            }
            if let Some(width) = width {
                combo = combo.width(width);
            }
            if truncate {
                combo = combo.truncate();
            }
            if let Some(style) = popup_style {
                combo = combo.popup_style(style);
            }
            let shown = |ui: &mut egui::Ui| {
                let out = combo.show_ui(ui, contents);
                if let Some(color) = selected_color {
                    let spacing = ui.spacing();
                    let mut room = out.response.rect.shrink2(spacing.button_padding);
                    room.max.x -= spacing.icon_spacing + spacing.icon_width;
                    color::paint(ui, room, None, color);
                    color::speak(ui, out.response.id, color);
                }
                out
            };
            return if enabled {
                shown(ui)
            } else {
                ui.add_enabled_ui(false, shown).inner
            };
        };
        let variant = if enabled && ui.is_enabled() {
            RoleVariant::Normal
        } else {
            RoleVariant::Disabled
        };
        let popup_style = popup_style.or_else(|| {
            native_theme_egui::role_modifier(ui, list_role(atlas.resolved(ui.ctx())), variant)
                .map(|list| scope::with_stated_edge_fade(ui.ctx(), list))
        });
        // the style the rows are laid in, that of the area round them having its bar held whole
        let own_list = popup_style.clone();
        let popup_style = popup_style.map(|list| ScrollBars::popup_style(ui.ctx(), list));
        // Where the border's stated width is not finite, egui's own padding and arrow place
        // stand.
        let sides = atlas.resolved(ui.ctx()).and_then(Sides::of);
        let mark = atlas.resolved(ui.ctx()).map(|r| {
            let own = r.combo_box.chevron_shape.as_ref();
            Arrow::of(r, &r.combo_box.chevron(WidgetState::NONE)).shaped(own)
        });
        // the frame inside its box (K250, K254); one egui cannot lay out is none, and noted
        let room = (atlas.resolved(ui.ctx()))
            .and_then(|r| field_margin(r).ok())
            .unwrap_or(egui::Margin::ZERO);
        // a width that does not fit in the `Ui` with that room gives the part of the room that
        // does not fit up from the frame, so the drop-down takes no more than the `Ui`, or than
        // the width where that is wider
        let width = width.map(|width| {
            let fits = ui.available_width() - room.sum().x;
            width.min(fits.max(width - room.sum().x))
        });
        let caller = fade::Caller::of(ui);
        button::in_margin(ui, room, |ui| {
            scope::open(ui, Role::ComboBox, enabled, |ui| {
                // egui's id of the button: `from_id_salt` takes the salt it is given as the source
                // of one of its own (`IdSalt::new`, `egui-0.38.0/src/id_salt.rs`), which
                // `show_ui_dyn` makes persistent (`egui-0.38.0/src/containers/combo_box.rs:262`).
                let button_id = ui.make_persistent_id(egui::IdSalt::new(id_salt));
                let keyed = ui.is_enabled().then(|| keys(ui, button_id));
                let shown = keyed.flatten().unwrap_or(Shown {
                    text: selected_text,
                    color: selected_color,
                });
                let color = shown.color;
                let selected_text = if color.is_some() {
                    egui::WidgetText::default()
                } else {
                    shown.text
                };
                let swatch = atlas.resolved(ui.ctx()).and_then(|r| r.combo_box.swatch);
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
                let font = text::button_font(ui.style());
                let text_size = selected_text
                    .clone()
                    .into_galley(
                        ui,
                        Some(egui::TextWrapMode::Extend),
                        f32::INFINITY,
                        font.clone(),
                    )
                    .size();
                // the icon before the text, where no colour stands in their place
                let off = WidgetState::DISABLED;
                let off_theme = atlas.resolved(ui.ctx()).filter(|_| !ui.is_enabled());
                let image = selected_image.filter(|_| color.is_none());
                let image = image.map(|(image, side)| match off_theme {
                    Some(r) => {
                        let icon = icon::look(r, off);
                        (reads::picture(image, (None, None), &icon), side)
                    }
                    None => (image, side),
                });
                let side = image.as_ref().map(|(_, side)| *side);
                let own_tint = image
                    .as_ref()
                    .filter(|_| {
                        off_theme
                            .is_some_and(|r| fade::own_disabled_icon(off, |q| icon::look(r, q)))
                    })
                    .map(|(image, _)| image.image_options().tint);
                // the content egui lays, the taller of the text's line and the icon
                let line = side.map_or(text_size.y, |side| text_size.y.max(side));
                // The room the frame takes, as egui lays the button out by it
                // (`egui-0.37.0/src/atomics/container_atom.rs`, `ContainerAtom::measure` and
                // `SizedContainerAtom::paint_at`), in the look egui chooses for this pass, the open
                // one while the popup is open, else that of the state the drop-down's last response
                // left (`egui-0.38.0/src/containers/combo_box.rs:368-373`,
                // `egui-0.38.0/src/theme/mod.rs:26-48`); no class of this drop-down asks for a frame.
                let open = egui::ComboBox::is_open(ui.ctx(), button_id);
                if !open {
                    forget_rows(ui.ctx(), popup_id(button_id));
                }
                let look = if open {
                    ui.visuals().widgets.open
                } else if let Some(last) = ui.ctx().read_response(button_id) {
                    *ui.visuals().widgets.state(last.widget_state())
                } else {
                    ui.visuals().widgets.inactive
                };
                let margin = scope::button_margin(ui.style(), &look);
                // with an icon, the frame at least as tall as `combo_box.height_for` makes a field
                // of that content, less the room round the frame (kde-more.md K314); egui's
                // `ButtonStyle` takes `interact_size.y` for the button's least height
                if let Some(r) = atlas.resolved(ui.ctx()).filter(|_| side.is_some()) {
                    let frame = r.combo_box.height_for(WidgetState::NONE, line) - room.sum().y;
                    if frame.is_finite() {
                        let least = &mut ui.spacing_mut().interact_size.y;
                        *least = least.max(frame);
                    }
                }
                let end = atlas.resolved(ui.ctx()).and_then(|r| EndRoom::of(r, None));
                let width = width.or_else(|| rows_width(ui, ui.style(), (sides, end), &rows));
                let arrow = ui.spacing().icon_width;
                let arrow_gap = ui.spacing().icon_spacing;
                let combo = egui::ComboBox::from_id_salt(id_salt);
                let mut combo = match image {
                    Some((image, side)) => {
                        let image = button::in_icon_square(image, side);
                        combo.selected_text((image, selected_text.clone()))
                    }
                    None => combo.selected_text(selected_text.clone()),
                };
                // the style the open list is laid out in: the context's, which `Popup::show` gives
                // the popup's `Area`, with the list's laid over it
                // (`egui-0.38.0/src/containers/popup.rs`, `Popup::show`)
                let list_style = popup_style.as_ref().map(|modifier| {
                    let mut style = (*ui.ctx().global_style()).clone();
                    modifier.apply(&mut style);
                    style
                });
                // below scale 1 egui lays the list at least as wide as the drop-down, where Qt
                // lays it at its own size (K410): egui's frame is emptied and the list's laid
                // inside it ([`qt_rows`])
                let qt_sized = list_style
                    .as_ref()
                    .filter(|_| {
                        let one = egui::vec2(1.0, 1.0);
                        qt_popup_size(ui.ctx(), atlas.resolved(ui.ctx()), one).is_some()
                    })
                    .cloned();
                if let Some(style) = popup_style {
                    let style = if qt_sized.is_some() {
                        unframed(style)
                    } else {
                        style
                    };
                    combo = combo.popup_style(style);
                }
                if let Some(width) = width {
                    combo = combo.width(width);
                }
                let height = list_style.as_ref().and_then(|list| match swatch {
                    Some(swatch) if colors => {
                        rows_height(swatch.max_rows, color::row_height(ui, list, &swatch))
                    }
                    // rows the drop-down knows are texts alone ([`Item`])
                    _ => {
                        let icon = side.filter(|_| rows.is_empty());
                        shown_height(ui, list, atlas.resolved(ui.ctx())?, icon)
                    }
                });
                let height = list_style
                    .as_ref()
                    .and_then(|list| check::rows_within(atlas.resolved(ui.ctx()), list, height));
                let cap = height.unwrap_or(ui.spacing().combo_height);
                if qt_sized.is_some() {
                    combo = combo.height(f32::INFINITY);
                } else if let Some(height) = height {
                    combo = combo.height(height);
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
                // the icon and egui's gap after it, before the text
                let lead = side.map(|side| side + spacing.icon_spacing);
                let room = ui
                    .available_width()
                    .max(width.unwrap_or(spacing.combo_width))
                    - margin.sum().x
                    - spacing.icon_spacing
                    - spacing.icon_width;
                let room = match lead {
                    Some(lead) => room - lead,
                    None => room,
                };
                let arrow_side = spacing.icon_width;
                let text_size = selected_text
                    .into_galley(ui, Some(wrap_mode), room, font)
                    .size();
                let mut state = pass::pass_state(ui, button_id);
                if open {
                    state |= WidgetState::OPEN;
                }
                let resolved = atlas.resolved(ui.ctx());
                let ink = resolved.and_then(|r| Ink::of(ui, button_id, r, state));
                let arrow_box = std::rc::Rc::new(std::cell::Cell::new(None));
                let painted = std::rc::Rc::clone(&arrow_box);
                // the box behind the chevron, asked with its flags, painted once the field is laid
                let area = resolved.map(|r| r.combo_box.arrow_button(state));
                let shows_area = area.as_ref().is_some_and(small_parts::shows);
                combo = combo.icon(move |ui, rect, visuals, _open| {
                    // the button's edge as near as the icon's box tells it; placed on the
                    // button's own edge once egui has laid it, which rounds the box to its grid
                    let edge = rect.right() + margin.right;
                    let centre = sides.and_then(|s| s.column_centre(edge, border));
                    let under = shows_area.then(|| ui.painter().add(egui::Shape::Noop));
                    let at = text::next_shape(ui);
                    let arrow = (mark.as_ref(), ink);
                    let place = paint_chevron(ui, rect, visuals, grow, (centre, arrow));
                    painted.set(Some((place, at, under)));
                });
                let vertical = ui.layout().vertical_align();
                // the field's outer layers under it, in the state egui draws it in (the 0.8.3 spec,
                // E10)
                let field = resolved.map(|r| r.combo_box.field(state));
                let mut look = look;
                if let Some((r, field)) = resolved.zip(field.as_ref()) {
                    let widgets = &ui.visuals().widgets;
                    let of = |state: WidgetState| {
                        let slot = if state.contains(WidgetState::OPEN) {
                            widgets.open
                        } else if state.intersects(ACTIVE) {
                            widgets.active
                        } else if state.contains(WidgetState::HOVER) {
                            widgets.hovered
                        } else {
                            widgets.inactive
                        };
                        (slot.weak_bg_fill, slot.bg_stroke)
                    };
                    let rest = r.combo_box.field(WidgetState::NONE);
                    let parts = (&rest, field);
                    let ((fill, line), changing) =
                        motion::shown(ui.ctx(), (button_id, None), r, parts, state, of);
                    if changing {
                        look.weak_bg_fill = fill;
                        look.bg_stroke = line;
                        let widgets = &mut ui.visuals_mut().widgets;
                        for slot in [
                            &mut widgets.inactive,
                            &mut widgets.hovered,
                            &mut widgets.active,
                            &mut widgets.open,
                        ] {
                            slot.weak_bg_fill = fill;
                            slot.bg_stroke = line;
                        }
                    }
                }
                let slot = layers::Slot::take(ui);
                // the keys of a focused, closed drop-down (kde-more.md K185, QComboBox): Space opens
                // it as egui's click does, Alt+Down and F4 open it, Enter and Return pass on;
                // where the theme states no `QComboBox` ([`q_combo_box`]), egui's keys
                let ctx = ui.ctx().clone();
                let closed_focus = !open
                    && ui.is_enabled()
                    && resolved.is_some_and(q_combo_box)
                    && ctx.memory(|m| m.has_focus(button_id));
                if closed_focus && items::opening(&ctx) {
                    egui::Popup::open_id(&ctx, popup_id(button_id));
                }
                let model = resolved.and_then(PopUp::of);
                if let Some(model) = model.filter(|_| ui.is_enabled()) {
                    let popup = popup_id(button_id);
                    let held = ctx.memory(|m| m.has_focus(button_id));
                    if held && !open {
                        model.keep_focus(&ctx, button_id);
                    }
                    if !open {
                        ctx.data_mut(|d| d.insert_temp(focused_key(popup), held));
                    }
                    let focused = held && !popups::open_over(ui);
                    if !open && focused && model.opens(&ctx) {
                        egui::Popup::open_id(&ctx, popup);
                    }
                    model.press(&ctx, popup, ctx.read_response(button_id).as_ref());
                }
                let on_a_row = open && items::row_has_focus(&ctx, popup_id(button_id));
                let list_room = list_place::Room::of(resolved);
                let mut list_bars = None;
                let knows = !rows.is_empty();
                let contents = |ui: &mut egui::Ui| {
                    register_popup(ui, Role::ComboBoxList);
                    if let Some(model) = model {
                        model.own_keyboard(ui, button_id, knows);
                    }
                    let bars = bars::ListBars::begin(ui, own_list.as_ref());
                    let own = bars.own;
                    list_bars = Some(bars);
                    let contents = |ui: &mut egui::Ui| {
                        if let Some(own) = own {
                            ui.spacing_mut().scroll = own;
                        }
                        contents(ui)
                    };
                    let width = ui.ctx().read_response(button_id).map(|b| b.rect.width());
                    let Some(list) = qt_sized else {
                        if let Some(width) = width {
                            list_room.widen(ui, width);
                        }
                        return contents(ui);
                    };
                    let popup = popup_id(button_id);
                    let frame = egui::Frame::popup(&list);
                    let margin = frame.total_margin().sum();
                    let width = width.map(|width| list_room.width(width));
                    let inside = width.and_then(|width| {
                        qt_list_inside(ui.ctx(), resolved, popup, (margin, width, cap))
                    });
                    ui.scope(|ui| {
                        ui.set_style(list);
                        frame
                            .show(ui, |ui| match inside {
                                Some(inside) => qt_rows(ui, popup, inside, |ui, area| {
                                    area.show(ui, |ui| {
                                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                                        contents(ui)
                                    })
                                }),
                                None => contents(ui),
                            })
                            .inner
                    })
                    .inner
                };
                let rtl = resolved.is_some_and(|r| r.context.direction == Direction::Rtl);
                let first = text::next_shape(ui);
                // Enter passes on from the closed drop-down alone: an open list's rows, and a field
                // in it, take it (K185: Enter chooses the highlighted row and closes)
                let words = resolved.map(|r| r.combo_box.label(state));
                let past = resolved.is_some_and(keys::passed_by);
                let moved = list_place::Moved::begin(ui, list_room, popup_id(button_id), button_id);
                let (out, down) = text::settled_round(
                    ui,
                    words.as_ref(),
                    |own| own,
                    |ui| {
                        keys::passing_by(ui, past, button_id, |ui| {
                            if closed_focus {
                                keys::passing_enter(&ctx, || combo.show_ui(ui, contents))
                            } else {
                                combo.show_ui(ui, contents)
                            }
                        })
                    },
                );
                let button = out.response.rect;
                let list = laid_list(&ctx, &out.response);
                if let Some(moved) = moved {
                    moved.end(&ctx);
                }
                if let Some((layer, laid)) = list {
                    native_theme_egui::place_popup(&ctx, layer, out.response.layer_id, laid);
                }
                let centre = sides.and_then(|s| s.column_centre(button.right(), border));
                // the chevron's box from left to right, as the chevron is laid, in the arrow's
                // column, where the theme states none the chevron's own room
                let boxed = arrow_box.get().zip(area).and_then(|((place, ..), area)| {
                    let stated = centre.zip(sides.and_then(|s| s.column));
                    let column = stated.map(|(centre, width)| {
                        egui::Rangef::new(centre - 0.5 * width, centre + 0.5 * width)
                    });
                    let column = column.unwrap_or(place.x_range());
                    Some((small_parts::arrow_button(&area, column, button, rtl)?, area))
                });
                let centre = boxed.as_ref().map(|(at, _)| at.center().x).or(centre);
                let arrow = arrow_box.get().map(|(place, at, _)| {
                    let Some(x) = centre else {
                        return place;
                    };
                    let by = egui::vec2(x - place.center().x, 0.0);
                    ui.ctx().graphics_mut(|graphics| {
                        let list = graphics.entry(ui.layer_id());
                        list.mutate_shape(at, |clipped| clipped.shape.translate(by));
                    });
                    place.translate(by)
                });
                if rtl {
                    mirror(ui, first, button);
                }
                let boxed = boxed.map(|(at, part)| {
                    let at = if rtl { mirrored(at, button) } else { at };
                    if let Some((_, _, Some(under))) = arrow_box.get() {
                        let own = resolved
                            .map(|r| small_parts::own(state, |q| r.combo_box.arrow_button(q)));
                        let on = small_parts::Unfaded::of(ui.painter(), caller.taken(ui));
                        let shapes = on.shapes(at, &part, own.unwrap_or_default());
                        on.painter.set(under, egui::Shape::Vec(shapes));
                    }
                    at
                });
                if let Some((alpha, before)) = caller.taken(ui) {
                    let faded = (ui.opacity(), before);
                    let own = own_tint.map(fade::own);
                    fade::lift(ui.painter(), first, faded, None, own.as_slice());
                    // the text and the arrow dimmed with an opaque field fade with it as one
                    if let Some(r) = resolved {
                        let off = WidgetState::DISABLED;
                        let filled = |q| {
                            let field = r.combo_box.field(q);
                            reads::fill_of(&field, "combo_box.field(NONE).fill")
                                .ok()
                                .flatten()
                        };
                        let own_label = fade::own_disabled_label(off, |q| r.combo_box.label(q));
                        let arrow = ink.map_or(look.fg_stroke.color, |ink| ink.color);
                        let own_arrow = ink.is_some_and(|ink| ink.own_disabled);
                        let ground = fade::ground_of(r, ui.stack().bg_color())
                            .filter(|_| fade::own_disabled(off, filled).is_none());
                        let whole = |mark| fade::on_fill(ground, look.weak_bg_fill, mark, alpha);
                        let label = whole(look.text_color()).filter(|_| own_label.is_none());
                        fade::lift(ui.painter(), first, faded, label, &[]);
                        if let Some((_, at, _)) = arrow_box.get() {
                            let arrow = whole(arrow).filter(|_| !own_arrow);
                            fade::settle(ui, at, Some((alpha, before)), [arrow]);
                        }
                    }
                }
                if let Some(list_bars) = list_bars {
                    list_bars.paint(&ctx, button_id);
                }
                if let Some(field) = &field {
                    let rect = out.response.rect.expand(look.expansion);
                    slot.fill(ui, field, layers::Drawn::boxed(rect, &look));
                    part_boxes::restate(ui, first, rect, field);
                }
                if !egui::ComboBox::is_open(ui.ctx(), button_id) {
                    // with the focus still on the drop-down Enter is egui's click on it, which shuts
                    // the list with nothing chosen
                    let asked = color::asked(&ctx, popup_id(button_id));
                    if on_a_row && !asked && items::enter_passes(&ctx) {
                        keys::let_enter_pass(&ctx);
                    }
                    if let Some(model) = model.filter(|_| open) {
                        model.closed(&ctx, button_id);
                        // the focus it held for its list alone, which Tab gives it not
                        let focused = focused_key(popup_id(button_id));
                        let had = ctx.data(|d| d.get_temp::<bool>(focused)) == Some(true);
                        if past && !had {
                            ctx.memory_mut(|m| m.surrender_focus(button_id));
                        }
                    }
                    // a list opened again starts at the chosen row ([`row`])
                    ui.ctx()
                        .data_mut(|d| d.remove::<Current>(current_key(popup_id(button_id))));
                }
                // egui paints the selected text and the arrow's box as one block inside the
                // frame's total margin, the arrow growing to fill the row, so the text starts flush
                // left; the block, as tall as the taller of the two, is placed by the `Ui` layout's
                // `align2`, and the text is centred in its cell the block's height
                // (`egui-0.37.0/src/atomics/container_atom.rs`, `SizedContainerAtom::paint_at`). All
                // of it is egui's place, from left to right, and mirrored last.
                let placed = |rect| if rtl { mirrored(rect, button) } else { rect };
                let inner = egui::Rect::from_min_max(
                    egui::pos2(button.left() + margin.left, button.top() + margin.top),
                    egui::pos2(
                        button.right() - margin.right,
                        button.bottom() - margin.bottom,
                    ),
                );
                let high = text_size.y.max(arrow_side);
                let high = side.map_or(high, |side| high.max(side));
                let block = egui::Align2([egui::Align::Min, vertical])
                    .align_size_within_rect(egui::vec2(inner.width(), high), inner);
                let mut parts = Parts::default();
                let mut left = inner.left();
                if let Some((side, lead)) = side.zip(lead) {
                    parts.push(
                        "image",
                        placed(egui::Rect::from_min_size(
                            egui::pos2(left, block.center().y - 0.5 * side),
                            egui::Vec2::splat(side),
                        )),
                    );
                    left += lead;
                }
                parts.push(
                    "text",
                    placed(egui::Rect::from_min_size(
                        egui::pos2(left, block.center().y - 0.5 * text_size.y + down),
                        text_size,
                    )),
                );
                if let Some(arrow) = arrow {
                    parts.push("arrow", placed(arrow));
                }
                if let Some(boxed) = boxed {
                    parts.push("arrow_button", boxed);
                }
                if let Some(color) = color {
                    // the label's room: inside the field's padding, before the arrow's column
                    let rest = resolved.map(|r| r.combo_box.field(WidgetState::NONE));
                    let [top, _, bottom, _] = rest.as_ref().map(padding_of).unwrap_or_default();
                    let inside = |side: Option<f32>, own: f32| {
                        let side = side.and_then(scope::length);
                        side.map_or(own, |side| side + border)
                    };
                    let column = sides.and_then(|s| s.column_room(border));
                    let right = match (column, arrow) {
                        (Some(column), _) => button.right() - column,
                        (None, Some(arrow)) => arrow.left() - arrow_gap,
                        (None, None) => inner.right(),
                    };
                    let room = egui::Rect::from_min_max(
                        egui::pos2(inner.left(), button.top() + inside(top, margin.top)),
                        egui::pos2(right, button.bottom() - inside(bottom, margin.bottom)),
                    );
                    let place = placed(color::in_field(room, swatch.as_ref(), rtl));
                    color::paint(ui, place, swatch.as_ref(), color);
                    parts.push("color", place);
                    color::speak(ui, out.response.id, color);
                }
                parts.store(ui.ctx(), out.response.id);
                out
            })
        })
    }
}

/// The room round a drop-down's frame inside its box, `combo_box.field(NONE).margin`: each side
/// where the theme states it (kde-more.md K250, K254: Breeze's outline is the widget less 1 on
/// each side), none where it does not, as egui's drop-down has none; `Err(home)` at the first
/// side stated as no length egui's whole-point margin holds. An editable drop-down's frame is its
/// whole box (`combo_box.edit_height`), with no margin.
pub(crate) fn field_margin(r: &NtResolvedTheme) -> Result<egui::Margin, &'static str> {
    button::margin_of(
        &r.combo_box.field(WidgetState::NONE),
        button::Homes {
            top: "combo_box.field(NONE).margin.top",
            right: "combo_box.field(NONE).margin.right",
            bottom: "combo_box.field(NONE).margin.bottom",
            left: "combo_box.field(NONE).margin.left",
        },
    )
}

/// `rect` mirrored in `field`.
fn mirrored(rect: egui::Rect, field: egui::Rect) -> egui::Rect {
    let across = field.left() + field.right();
    rect.translate(egui::vec2(across - rect.left() - rect.right(), 0.0))
}

/// Mirrors what egui's `ComboBox` drew in `field`, the shapes of `ui`'s layer from `first` on, its
/// text and the arrow: it has no side option. The field itself is its own mirror image.
fn mirror(ui: &egui::Ui, first: egui::layers::ShapeIdx, field: egui::Rect) {
    text::each_shape(ui, first, |shape| {
        let rect = match &*shape {
            egui::Shape::Noop | egui::Shape::Rect(_) => return,
            egui::Shape::Text(text) => text.galley.rect.translate(text.pos.to_vec2()),
            shape => shape.visual_bounding_rect(),
        };
        shape.translate(egui::vec2(mirrored(rect, field).left() - rect.left(), 0.0));
    });
}

/// A row of the drop-down's open list, `atoms` its content and `selected` whether it is the
/// chosen one: the signature of `egui::Ui::selectable_label`, an `egui::Button` with
/// `.selected(selected)`, so that a screen reader hears the choice.
///
/// Where the theme states `combo_box.list` or `combo_box.item`, the list has one current row,
/// as KDE's (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K132): the row the pointer
/// was on last or the focus has come to, the chosen one until then; it stays when the pointer leaves the list, and a
/// pointer that moves to another row takes a row's focus along. The current
/// row is drawn in `combo_box.item(HOVER)`, with `PRESSED` while a pointer button is down on
/// it, every other row in `combo_box.item(NONE)`, a disabled one's `DISABLED`, with `SELECTED`
/// the chosen one where the list is GTK's or WinUI's, which light it beside the pointer's, its text in
/// `combo_box.item_label`'s, the item alone: no list view's row, highlight or label under it
/// (kde-more.md K862: the popup's rows are no list view's), a property the item leaves
/// unstated egui's own; and an image at `combo_box.item_icon`'s opacity in the row's state, else
/// `list.item_icon`'s, where stated, egui's own otherwise (the greys of a disabled row's picture
/// are the caller's to give, `native_theme::icons::gray_icon`, and the colour of a one-colour icon
/// its tint). The rows of one list are the rows
/// added to one popup; [`ComboBox`] starts a list opened again at the chosen row. The first of
/// them takes `combo_box.first_row_padding` above and below where the theme states it, the room
/// it has more than the others below its content (kde-more.md K982: KDE's first row is 31 high,
/// every other one 30).
///
/// An image before the row's text is its icon, each of these where the theme states it
/// (kde-more.md K1282): an image without a size of its own (egui's default fit) takes
/// `combo_box.item_icon`'s, else `list.icon_size`; `combo_box.item_icon_text_gap`, else
/// `list.icon_text_gap`, lies between it and the text, as between all the contents of the row; and
/// the row's content is as high as the larger of the text's line and the icon and
/// `combo_box.item_icon_room` (KDE's row with a 16 px icon is 32 high). A drop-down's open list is
/// high enough for its rows with icons where its own text has one ([`ComboBox::selected_image`]).
///
/// Where the theme states `combo_box.item_check_placement`, the chosen row shows `marks.check`
/// there, in the middle of its height, in `combo_box.item_check`'s colour, where unstated in the row's
/// text's, and every row keeps its room.
///
/// Under every theme the chosen row is scrolled into view as the list opens, and not again while
/// it is open.
///
/// Without an atlas, or where the theme states neither, it is
/// `egui::Button::selectable(selected, atoms)`, `Ui::selectable_label`'s button.
pub fn row<'a>(
    ui: &mut egui::Ui,
    selected: bool,
    atoms: impl egui::IntoAtoms<'a>,
) -> egui::Response {
    let response = list_row(ui, false, selected, atoms);
    if response.clicked_by(egui::PointerButton::Primary) {
        native_theme_egui::linger_popup(ui);
    }
    response
}

/// [`row`], which keeps a current row too where the theme states none but the list's keys move
/// it (`keyed`): that row is then in egui's look of a chosen one.
fn list_row<'a>(
    ui: &mut egui::Ui,
    keyed: bool,
    selected: bool,
    atoms: impl egui::IntoAtoms<'a>,
) -> egui::Response {
    laid_row(ui, keyed, selected, atoms).0
}

/// [`list_row`] and the part of its rectangle every row of the list has, its content in the
/// middle of it: the whole row but the first one's room of its own ([`FirstRow`]). Over it the
/// bar `combo_box.selection_indicator` states for the row's flags, `SELECTED` the chosen row's.
fn laid_row<'a>(
    ui: &mut egui::Ui,
    keyed: bool,
    selected: bool,
    atoms: impl egui::IntoAtoms<'a>,
) -> (egui::Response, egui::Rect) {
    let (response, row) = bare_row(ui, keyed, selected, atoms);
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    if let Some(r) = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx())) {
        let mut state = WidgetState::NONE;
        if selected {
            state |= WidgetState::SELECTED;
        }
        if !ui.is_enabled() {
            state |= WidgetState::DISABLED;
        } else if response.is_pointer_button_down_on() {
            state |= WidgetState::HOVER | WidgetState::PRESSED;
        } else if response.hovered() {
            state |= WidgetState::HOVER;
        }
        let rtl = r.context.direction == Direction::Rtl;
        small_parts::paint_bar(ui, fade::outer_fade(ui), row, (state, rtl), |q| {
            r.combo_box.selection_indicator(q)
        });
    }
    (response, row)
}

/// [`laid_row`] without the bar.
fn bare_row<'a>(
    ui: &mut egui::Ui,
    keyed: bool,
    selected: bool,
    atoms: impl egui::IntoAtoms<'a>,
) -> (egui::Response, egui::Rect) {
    let whole = |response: egui::Response| {
        let rect = response.rect;
        (response, rect)
    };
    let atlas = ThemeAtlas::from_ctx(ui.ctx());
    let themed = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
    let r = themed.filter(|r| one_current_row(r));
    let check = check::Check::of(themed);
    let mut atoms = atoms.into_atoms();
    // the chosen row's mark in egui's own look of a row
    let plain_mark = |ui: &mut egui::Ui, response: &egui::Response, current, label| {
        if let Some(check) = check.as_ref().filter(|_| selected) {
            let state = pass::pass_state(ui, response.id);
            let text = ui.visuals().override_text_color.unwrap_or_else(|| {
                let look = ui.style().interact_selectable(response, current);
                look.text_color()
            });
            check.paint(ui, (response.rect, false), state, (label, text));
        }
    };
    if r.is_none() && !keyed {
        if let Some(check) = &check {
            check.make_room(ui, &mut atoms);
        }
        let first = text::next_shape(ui);
        let response = ui.add(egui::Button::selectable(selected, atoms));
        let label = fade::outer_fade(ui)
            .zip(themed)
            .and_then(|((_, before), r)| {
                let label = chosen_label(ui, r, selected);
                fade::lift(ui.painter(), first, (ui.opacity(), before), label, &[]);
                label
            });
        plain_mark(ui, &response, selected, label);
        if themed.is_some() && opens_at(ui, selected) {
            response.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
        }
        return whole(response);
    }
    let own_room = r
        .filter(|_| is_first_row(ui))
        .and_then(|r| FirstRow::of(r, ui.spacing().button_padding.y));
    let rtl = r.is_some_and(|r| r.context.direction == Direction::Rtl);
    let mut scope = egui::UiBuilder::new();
    if rtl && ui.layout().is_vertical() {
        // egui's `Button` puts its content where the `Ui`'s layout does
        scope = scope.layout(ui.layout().with_cross_align(egui::Align::Max));
    }
    let outer = fade::outer_fade(ui);
    ui.scope_builder(scope, |ui| {
        // The id egui's `Button::atom_ui` gives the row: the scope's next.
        let id = ui.next_auto_id();
        let (is_current, shown) = current_row(ui, id, selected);
        // the list of GTK's editable drop-down has one current row too, the one with the focus
        let lit = gtk::lit(ui, id);
        let is_current = lit.unwrap_or(is_current);
        let reveal = |response: egui::Response| {
            if shown {
                response.scroll_to_me_animation(None, egui::style::ScrollAnimation::none());
            }
            response
        };
        let Some(r) = r else {
            if let Some(check) = &check {
                check.make_room(ui, &mut atoms);
            }
            let first = text::next_shape(ui);
            let response = ui.add(egui::Button::selectable(is_current, atoms));
            let label = outer.zip(themed).and_then(|((_, before), r)| {
                let label = chosen_label(ui, r, is_current);
                fade::lift(ui.painter(), first, (ui.opacity(), before), label, &[]);
                label
            });
            plain_mark(ui, &response, is_current, label);
            return whole(reveal(response));
        };
        let qt = lights_one_row(r) || lit.is_some();
        let state = if !qt {
            // the chosen row has a look of its own beside the pointer's, where the theme states it
            let chosen = if selected {
                WidgetState::SELECTED
            } else {
                WidgetState::NONE
            };
            pass::pass_state(ui, id) | chosen
        } else if !ui.is_enabled() {
            WidgetState::DISABLED
        } else if is_current
            && ui
                .ctx()
                .read_response(id)
                .is_some_and(|r| r.is_pointer_button_down_on())
        {
            WidgetState::HOVER | WidgetState::PRESSED
        } else if is_current {
            WidgetState::HOVER
        } else {
            WidgetState::NONE
        };
        let mut look = RowLook::of(r, state, &mut Vec::new());
        if qt && !is_current {
            // egui hides a resting row's frame (`Button::selectable`); a row that is not the
            // current one keeps it hidden in every state, a focused one too, as KDE highlights
            // one row (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K132)
            look.fill = look.fill.or(Some(egui::Color32::TRANSPARENT));
            look.line = look.line.or(Some(egui::Color32::TRANSPARENT));
        }
        look.lay(ui.visuals_mut());
        let icon = icon::look(r, state);
        let words = item_label(r, state);
        let own_icon = fade::own_disabled_icon(state, |q| icon::look(r, q));
        // the tints of the images the theme dims itself, which take no fade
        let mut tints = Vec::new();
        atoms.map_images(|image| {
            let image = reads::picture(image, (None, None), &icon);
            if own_icon {
                tints.push(fade::own(image.image_options().tint));
            }
            image
        });
        let high = line(ui, ui.style());
        icon::lay(ui, r, &mut atoms, high);
        if let Some(check) = &check {
            check.make_room(ui, &mut atoms);
        }
        if rtl {
            button::from_right(&mut atoms);
        }
        // at rest the one current row shows its frame, in the other lists the chosen row in the
        // theme's fill (WinUI's), in egui's own where the theme states none, and not where it
        // states that it has none (GNOME's, which has a mark alone)
        let filled = look.fill != Some(egui::Color32::TRANSPARENT);
        let framed = is_current && (qt || filled);
        let button = egui::Button::selectable(selected, atoms).frame_when_inactive(framed);
        let first = text::next_shape(ui);
        let response = text::settled(ui, Some(&words), |ui| ui.add(button));
        let label = outer.and_then(|(_, before)| {
            let own_fill = fade::own_disabled(state, |q| RowLook::of(r, q, &mut Vec::new()).fill);
            let label = fade::own_disabled_label(state, |q| item_label(r, q))
                .map(fade::own)
                .or_else(|| chosen_label(ui, r, selected).filter(|_| own_fill.is_none()));
            let opacity = (ui.opacity(), before);
            fade::lift(ui.painter(), first, opacity, label, &tints);
            label
        });
        let text = reads::text_color_of(&words).unwrap_or_else(|| {
            let look = ui.style().interact_selectable(&response, selected);
            look.text_color()
        });
        let (response, shared) = match own_room {
            Some(room) => {
                let shared = response.rect.translate(egui::vec2(0.0, room.down));
                (reveal(room.grow(ui, first, response)), shared)
            }
            None => whole(reveal(response)),
        };
        if let Some(check) = check.as_ref().filter(|_| selected) {
            check.paint(ui, (shared, rtl), state, (label, text));
        }
        (response, shared)
    })
    .inner
}

/// Whether the next row of the open list `ui` is in is its first of this pass. Asked once for
/// each row, in their order.
fn is_first_row(ui: &egui::Ui) -> bool {
    let key = ui
        .layer_id()
        .id
        .with("native_theme_egui_widgets::combo_box::first_row");
    let pass = ui.ctx().cumulative_pass_nr();
    ui.ctx().data_mut(|d| {
        let last = d.get_temp::<u64>(key);
        d.insert_temp(key, pass);
        last != Some(pass)
    })
}

/// Whether the next row of the open list `ui` is in, `selected` whether it is the chosen one, is
/// to be scrolled into view as the list opens: the chosen row in the first pass that draws the
/// list, not one that only measures it, after a pass that did not. In no later pass: the user
/// scrolls the list then. Asked once for each row.
fn opens_at(ui: &egui::Ui, selected: bool) -> bool {
    /// The last pass a list was laid in, and the one that first drew it since it opened.
    #[derive(Clone, Copy, Default)]
    struct Opening {
        pass: u64,
        drawn: Option<u64>,
    }
    let key = ui
        .layer_id()
        .id
        .with("native_theme_egui_widgets::combo_box::opening");
    let pass = ui.ctx().cumulative_pass_nr();
    let sizing = ui.is_sizing_pass();
    ui.ctx().data_mut(|d| {
        let opening = d.get_temp_mut_or_default::<Opening>(key);
        if opening.pass.saturating_add(1) < pass {
            opening.drawn = None;
        }
        opening.pass = pass;
        if !sizing && opening.drawn.is_none() {
            opening.drawn = Some(pass);
        }
        selected && opening.drawn == Some(pass)
    })
}

/// What the first row of an open list has beyond the others, which egui lays with its one
/// padding above and below: `combo_box.first_row_padding`'s top and bottom (kde-more.md K982).
#[derive(Clone, Copy, Debug)]
struct FirstRow {
    /// How much lower its content lies below its top than in another row.
    down: f32,
    /// How much higher it is than another row of the same content.
    more: f32,
}

impl FirstRow {
    /// The first row's room where the theme states the list and a padding of its first row that is
    /// together more than `padding`, the other rows', above and below.
    fn of(r: &NtResolvedTheme, padding: f32) -> Option<Self> {
        let own = r
            .combo_box
            .first_row_padding
            .filter(|_| one_current_row(r))?;
        let (top, bottom) = (scope::length(own.top)?, scope::length(own.bottom)?);
        let (down, more) = (top - padding, top + bottom - padding - padding);
        (more > 0.0).then_some(Self { down, more })
    }

    /// The row `response`, drawn as every other in the shapes of `ui`'s layer from `first` on,
    /// made higher by `more`, its box with it, and its content moved.
    fn grow(
        self,
        ui: &mut egui::Ui,
        first: egui::layers::ShapeIdx,
        response: egui::Response,
    ) -> egui::Response {
        text::each_shape(ui, first, |shape| match shape {
            egui::Shape::Noop => {}
            egui::Shape::Rect(frame) if frame.brush.is_none() => frame.rect.max.y += self.more,
            shape => shape.translate(egui::vec2(0.0, self.down)),
        });
        let mut rect = response.rect;
        rect.max.y += self.more;
        let _ = ui.advance_cursor_after_rect(rect);
        ui.interact(rect, response.id, response.sense)
    }
}

/// The label of a row `egui::Button::selectable` paints in a disabled `ui`, where it is `chosen`
/// and egui fills it from `selection`, faded with that fill as one ([`fade::on_fill`]); `None` for
/// another row, which egui paints no fill under.
fn chosen_label(ui: &egui::Ui, r: &NtResolvedTheme, chosen: bool) -> Option<fade::Shown> {
    let (alpha, _) = fade::outer_fade(ui).filter(|_| chosen)?;
    let v = &ui.visuals().selection;
    let ground = fade::ground_of(r, ui.stack().bg_color());
    fade::on_fill(ground, v.bg_fill, v.stroke.color, alpha)
}

/// Whether the row `id`, the next of the open list `ui` is in, is the list's current one, the
/// chosen one (`selected`) until the pointer or a key has moved it; and whether it is to be
/// scrolled into view now. Asked once for each row, in their order. Where the installed theme
/// states neither `QComboBox` nor `NsPopUpButton` ([`lights_one_row`]) the list has no current
/// row of its own: the chosen one is it, scrolled to only as the list opens ([`opens_at`]).
fn current_row(ui: &egui::Ui, id: egui::Id, selected: bool) -> (bool, bool) {
    if !lights_one_row_in(ui.ctx()) {
        return (selected, opens_at(ui, selected));
    }
    let key = current_key(ui.layer_id().id);
    let pass = ui.ctx().cumulative_pass_nr();
    let mut current: Current = ui
        .ctx()
        .data(|d| d.get_temp(key))
        .unwrap_or_else(Current::opened);
    // a list not drawn in the last pass was closed: opened again, in a stock
    // `egui::ComboBox` too, it starts at the chosen row
    if current.pass.saturating_add(1) < pass {
        current = Current::opened();
    }
    if current.pass != pass {
        current.rows = std::mem::take(&mut current.seen);
        current.pass = pass;
        let pointer = ui.input(|i| i.pointer.latest_pos());
        if current.led.is_some_and(|at| at != pointer) {
            current.led = None;
        }
        // egui hit-tests this pass's pointer against the last pass's rectangles before any
        // widget is added (`Context::read_response`), so the row under it is known here,
        // before the rows above it are drawn
        let hovered = current
            .rows
            .iter()
            .position(|row| ui.ctx().read_response(*row).is_some_and(|r| r.hovered()));
        let focused = ui.memory(|m| m.focused());
        let focused = current.rows.iter().position(|row| focused == Some(*row));
        if focused.is_some() && focused != current.focused {
            current.row = focused;
            current.led = Some(pointer);
            current.reveal = true;
        } else if current.led.is_none() && hovered.is_some() {
            current.row = hovered;
        }
        current.focused = focused;
        // the pointer takes the focus of a row along
        if current.led.is_none()
            && focused.is_some()
            && focused != current.row
            && let Some((row, id)) = current
                .row
                .and_then(|row| Some((row, *current.rows.get(row)?)))
        {
            ui.memory_mut(|m| m.request_focus(id));
            current.focused = Some(row);
        }
    }
    current.seen.push(id);
    let is_current = current.is_last(selected);
    let reveal = is_current && current.reveal && !ui.is_sizing_pass();
    if reveal {
        current.reveal = false;
    }
    ui.ctx().data_mut(|d| d.insert_temp(key, current));
    (is_current, reveal)
}

/// Whether `r` runs the drop-down as a `QComboBox` (`combo_box.interaction` `QComboBox`): the
/// keys of the closed and of the open drop-down, plain and editable, the focus kept on it while
/// its list is open, and the list's one current row, the pointer's and the keys' (K185, K132).
/// Where it is `None` its keys, its focus and its rows' highlight are egui's `ComboBox`'s; the
/// other models are [`PopUp`]'s.
fn q_combo_box(r: &NtResolvedTheme) -> bool {
    r.combo_box.interaction == Some(ComboBoxInteraction::QComboBox)
}

/// Whether the open list has one current row, the pointer's and the keys': `QComboBox`'s (K132),
/// and `NsPopUpButton`'s, the chosen row as the list opens (MENUS-5.1), the keys a menu's
/// (F2I-11).
fn lights_one_row(r: &NtResolvedTheme) -> bool {
    q_combo_box(r) || PopUp::of(r) == Some(PopUp::AppKit)
}

/// [`lights_one_row`] of the theme installed in `ctx`; `false` without an atlas.
fn lights_one_row_in(ctx: &egui::Context) -> bool {
    ThemeAtlas::from_ctx(ctx).is_some_and(|atlas| atlas.resolved(ctx).is_some_and(lights_one_row))
}

/// Whether the theme states the drop-down's list or its row (`combo_box.list(NONE)`,
/// `combo_box.item(HOVER)`), so that the list has one current row ([`row`]).
fn one_current_row(r: &NtResolvedTheme) -> bool {
    !r.combo_box.list(WidgetState::NONE).stated.is_empty()
        || !r.combo_box.item(WidgetState::HOVER).stated.is_empty()
}

/// The role a drop-down's open list is laid in under the theme `r`, the one [`ComboBox`] gives
/// its list where the caller gives no popup style ([`ComboBox::popup_style`]): the list's own,
/// `Role::ComboBoxList`, where `r` states `combo_box.list(NONE)` or `combo_box.item(HOVER)`;
/// where it states neither, or with no theme, the drop-down's, `Role::ComboBox`, as before
/// 0.8.3: each row at least as tall as the field (`combo_box.field(NONE).min_size[1]`), padded
/// as the field, the base style's gap between rows and its popup frame (the 0.8.3 spec's E3:
/// where neither is stated the rows stay as they were). Give egui's own `ComboBox` the same
/// list with `native_theme_egui::role_modifier(ui, list_role(r), variant)` as its popup style.
#[must_use]
pub fn list_role(r: Option<&NtResolvedTheme>) -> Role {
    if r.is_some_and(one_current_row) {
        Role::ComboBoxList
    } else {
        Role::ComboBox
    }
}

/// The id of popup of the drop-down `button_id`: egui's `ComboBox::widget_to_popup_id`
/// (`egui-0.38.0/src/containers/combo_box.rs`), the id of the popup's `Area` and so of the layer
/// its rows are in.
fn popup_id(button_id: egui::Id) -> egui::Id {
    button_id.with("popup")
}

/// The layer of the open list of the drop-down whose button is `button` and the place egui laid
/// it at, for it to land on whole device pixels as KDE's Qt puts a popup on X11 (K558,
/// `native_theme_egui::place_popup`): egui's `ComboBox` lays it in a menu's layer of
/// [`popup_id`], against the button, as `egui::Popup::menu` with the button's width lays it
/// (`egui-0.38.0/src/containers/combo_box.rs`, `combo_box_dyn`). Read after the list is shown,
/// while the button's layer stands as it did for it ([`list_place::Moved`]), the place is laid
/// from the list's size of this pass, egui's from the last pass's: where the two differ on an
/// axis, the list stays where egui put it on that axis.
fn laid_list(ctx: &egui::Context, button: &egui::Response) -> Option<(egui::LayerId, egui::Pos2)> {
    let popup = popup_id(button.id);
    if !egui::Popup::is_id_open(ctx, popup) {
        return None;
    }
    let layer = egui::LayerId::new(egui::PopupKind::Menu.order(), popup);
    let laid = egui::Popup::from_response(button)
        .id(popup)
        .gap(0.0)
        .width(button.rect.width())
        .get_popup_rect()?;
    Some((layer, laid.min))
}

/// How many advances of an "x" Qt's drop-down without a row takes for its text
/// (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K250, measured).
const EMPTY_TEXT: f32 = 7.0;

/// The width a drop-down of `rows` in the role's `style` takes for the widest of them: where the
/// theme states `combo_box.text_end_room` (`end`), the leading line and padding (`end`'s
/// `leading`, else the theme's left padding and line as egui pads the button), the widest text
/// and that room, as Qt measures a row's text (`QFontMetrics::boundingRect`,
/// `native_theme_egui::fonts::bounding_width`, K251, where the theme states
/// `typography.text_metrics`; by its advance where it states none or that rule does not reach the
/// text's face, as a character the face lacks) and takes [`EMPTY_TEXT`] advances of an
/// "x" in whole pixels without a row where it states that metrics
/// (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K250, K762); else as egui lays it
/// (`egui-0.38.0/src/containers/combo_box.rs`, `combo_box_dyn`), the text in the theme's left
/// padding on both sides and the arrow's box after it. No wider than `ui`; `None` without rows
/// where the theme states no `text_end_room` or no Qt metrics.
fn rows_width(
    ui: &egui::Ui,
    style: &egui::Style,
    (sides, end): (Option<Sides>, Option<EndRoom>),
    rows: &[String],
) -> Option<f32> {
    let font = text::button_font(style);
    let laid = |row: &str| {
        let color = egui::Color32::PLACEHOLDER;
        ui.fonts_mut(|fonts| fonts.layout_no_wrap(row.to_owned(), font.clone(), color))
    };
    let widest = rows
        .iter()
        .map(|row| {
            let measured = end.and_then(|_| bounding_width(ui.ctx(), &font, row));
            measured.unwrap_or_else(|| laid(row).size().x)
        })
        .reduce(f32::max);
    let words = match (widest, end) {
        (Some(words), _) => words,
        (None, Some(_)) if text::qt_metrics(ui.ctx()) => EMPTY_TEXT * laid("x").size().x.round(),
        (None, Some(_)) => return None,
        (None, None) => return None,
    };
    let look = style.visuals.widgets.inactive;
    let mut padded = style.clone();
    if let Some(left) = sides.and_then(|s| s.left) {
        let border = sides.and_then(|s| s.border);
        padded.spacing.button_padding.x = left + border.unwrap_or(look.bg_stroke.width);
    }
    let margin = scope::button_margin(&padded, &look);
    let spacing = &style.spacing;
    let width = match end {
        Some(end) => end.leading.unwrap_or(margin.left) + words + end.room,
        None => words + margin.sum().x + spacing.icon_spacing + spacing.icon_width,
    };
    let room = if ui.is_sizing_pass() {
        f32::INFINITY
    } else {
        ui.max_rect().width()
    };
    Some(width.min(room).max(spacing.combo_width))
}

/// `text` in `font` as Qt's `QFontMetrics::boundingRect` measures it at the scale it is drawn
/// at ([`text::QtWidth::Bounding`]), kept from pass to pass while it is asked for.
fn bounding_width(ctx: &egui::Context, font: &egui::FontId, text: &str) -> Option<f32> {
    text::qt_width(ctx, font, text, text::QtWidth::Bounding)
}

/// What a drop-down sized to its rows takes beside its widest text where the theme states it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EndRoom {
    /// `combo_box.text_end_room`: from the text's end to the trailing edge.
    pub(crate) room: f32,
    /// The leading line and padding, where they are not the drop-down's own.
    pub(crate) leading: Option<f32>,
}

impl EndRoom {
    /// `combo_box.text_end_room` where stated and finite, with `leading`.
    pub(crate) fn of(r: &NtResolvedTheme, leading: Option<f32>) -> Option<Self> {
        let room = r.combo_box.text_end_room.and_then(scope::length)?;
        Some(Self { room, leading })
    }
}

/// The open list's greatest height, `combo_box.max_rows` rows
/// (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K132), each a row of one line of a button egui lays out in `list`, the list's style
/// (`egui-0.38.0/src/theme/default_style.rs`, `StyleProvider<ButtonStyle>`): its text's line,
/// the Body font's row and `extra_text_line_spacing` (`egui-0.38.0/src/widget_text.rs`,
/// `WidgetText::into_galley_impl`), rounded to whole pixels as epaint rounds a row
/// (`epaint-0.38.0/src/text/text_layout.rs`, `galley_from_rows`), within `button_padding`
/// above and below, at least `interact_size.y`. The drop-down's cell writes `combo_height` from
/// the row before that rounding, which it cannot know; the `Area` of the list keeps the height
/// of its first pass (`egui-0.38.0/src/containers/area.rs`, `Prepared::content_ui`), so the
/// rows are counted here, at the pass's pixel density, the first with its own room
/// ([`FirstRow`]). With icons, `icon` their side, each row's content is as high as
/// [`icon::content_height`] says where the theme states `combo_box.item_icon_room`. `None` where
/// the theme states no `max_rows` or it is not finite.
fn shown_height(
    ui: &egui::Ui,
    list: &egui::Style,
    r: &NtResolvedTheme,
    icon: Option<f32>,
) -> Option<f32> {
    let padding = list.spacing.button_padding.y;
    let line = line(ui, list);
    let content = match icon.filter(|_| r.combo_box.item_icon_room.is_some()) {
        Some(side) => icon::content_height(r, line, side),
        None => line,
    };
    let row = (padding + content + padding).max(list.spacing.interact_size.y);
    let rows = rows_height(r.combo_box.max_rows?, row)?;
    Some(match FirstRow::of(r, padding) {
        Some(room) => rows + room.more,
        None => rows,
    })
}

/// The size, on each axis, of a popup asked `asked` logical pixels where the theme states
/// `layout.popup_placement` `GlobalRounded` and the pass's pixel density `s` is below 1: `r(s ×
/// L)` device pixels (`PopupPlacement::device_size`; kde-more.md K408, K410), as Qt lays it, a
/// pixel smaller than asked as often as larger, never grown to fit what it holds. `None`
/// elsewhere, where egui's own size stands.
pub(crate) fn qt_popup_size(
    ctx: &egui::Context,
    r: Option<&NtResolvedTheme>,
    asked: egui::Vec2,
) -> Option<egui::Vec2> {
    let placement = r?
        .layout
        .popup_placement
        .filter(|p| *p == PopupPlacement::GlobalRounded)?;
    let s = ctx.pixels_per_point();
    if s >= 1.0 {
        return None;
    }
    let width = placement.device_size(s, asked.x)? / s;
    let height = placement.device_size(s, asked.y)? / s;
    Some(egui::vec2(width, height))
}

/// What `add` lays in a popup's `frame` in `ui`, the popup's own frame emptied
/// (`egui::Frame::NONE`): where [`qt_popup_size`] gives a size for the frame's natural one, its
/// content's size and the frame's margin, the frame is that size, its content at its start, as
/// Qt lays a popup `r(s × L)` device pixels on each axis below scale 1 (kde-more.md K408, K410);
/// elsewhere `frame.show`'s. Where Qt's size is smaller than the natural one, by less than a
/// device pixel, the content stays inside the frame's margin.
#[cfg(feature = "datepicker")]
pub(crate) fn qt_sized_frame<R>(
    ui: &mut egui::Ui,
    r: Option<&NtResolvedTheme>,
    frame: egui::Frame,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    if r.is_none_or(|r| r.layout.popup_placement != Some(PopupPlacement::GlobalRounded))
        || ui.ctx().pixels_per_point() >= 1.0
    {
        return frame.show(ui, add).inner;
    }
    let back = ui.painter().add(egui::Shape::Noop);
    let mut prepared = frame.begin(ui);
    let out = add(&mut prepared.content_ui);
    let content = prepared.content_ui.min_rect();
    let margin = frame.total_margin().sum();
    let natural = egui::vec2(content.width() + margin.x, content.height() + margin.y);
    let laid = qt_popup_size(ui.ctx(), r, natural).unwrap_or(natural);
    let inside = egui::vec2((laid.x - margin.x).max(0.0), (laid.y - margin.y).max(0.0));
    let content = egui::Rect::from_min_size(content.min, inside);
    ui.painter().set(back, frame.paint(content));
    let _ = ui.allocate_rect(frame.outer_rect(content), egui::Sense::hover());
    out
}

/// The inside of the list `popup`'s frame where it is laid at Qt's size ([`qt_popup_size`]):
/// the list asked as wide as `width`, the drop-down's or the field's, or as its frame's `margin`
/// and its rows' natural width where that is wider, as egui grows its own list to its rows; and
/// as high as that margin and its rows' natural height up to `cap`, the shown height of
/// `max_rows`. The rows are laid after the size is chosen, so their size is the last pass's
/// ([`keep_rows`]); `None` where egui's own size stands.
fn qt_list_inside(
    ctx: &egui::Context,
    r: Option<&NtResolvedTheme>,
    popup: egui::Id,
    (margin, width, cap): (egui::Vec2, f32, f32),
) -> Option<QtList> {
    let kept = ctx.data(|d| d.get_temp::<egui::Vec2>(rows_key(popup)));
    let rows = kept.map_or(cap, |rows| rows.y.min(cap));
    let width = kept.map_or(width, |rows| width.max(margin.x + rows.x));
    let laid = qt_popup_size(ctx, r, egui::vec2(width, margin.y + rows))?;
    Some(QtList {
        inside: egui::vec2((laid.x - margin.x).max(0.0), (laid.y - margin.y).max(0.0)),
        scrolls: kept.is_none_or(|rows| rows.y > cap),
    })
}

/// A list laid at Qt's size ([`qt_list_inside`]).
#[derive(Clone, Copy, Debug)]
struct QtList {
    /// The inside of its frame.
    inside: egui::Vec2,
    /// Whether its rows pass `max_rows`' height, so that it scrolls; a list whose rows all
    /// stand in it is cut, never scrolled.
    scrolls: bool,
}

/// Keeps the list `popup`'s rows' natural size, `rows`, for [`qt_list_inside`], and asks for
/// the next pass where it changed.
fn keep_rows(ctx: &egui::Context, popup: egui::Id, rows: egui::Vec2) {
    let key = rows_key(popup);
    let kept = ctx.data(|d| d.get_temp::<egui::Vec2>(key));
    if kept != Some(rows) {
        ctx.data_mut(|d| d.insert_temp(key, rows));
        ctx.request_repaint();
    }
}

/// Drops what [`keep_rows`] kept of the closed list `popup`, so that it opens again at its
/// drop-down's width and grows to its rows as they are then: the rows are laid justified, so
/// their kept width is never less than the list's last, and a list kept from an earlier opening
/// would not narrow to shorter rows.
pub(crate) fn forget_rows(ctx: &egui::Context, popup: egui::Id) {
    ctx.data_mut(|d| d.remove::<egui::Vec2>(rows_key(popup)));
}

/// Where [`keep_rows`] keeps the list `popup`'s rows' height.
fn rows_key(popup: egui::Id) -> egui::Id {
    popup.with("native_theme_egui_widgets::combo_box::rows_height")
}

/// The list's rows in a vertical `ScrollArea` the size of the inside of a frame laid at Qt's
/// size ([`qt_list_inside`]): a larger list leaves room under its rows, a smaller one cuts its
/// last row, by less than a device pixel (kde-more.md K410), and scrolls only where its rows
/// pass `max_rows`' height: a cut list's area does not scroll, as egui would show a bar for the
/// fraction of a point cut (`egui-0.38.0/src/containers/scroll_area.rs`, a bar where the rows
/// pass the view's height rounded up). The room is taken first and the area laid in a child of
/// it cut to it, so what passes it, a row or a bar egui lays past the view's width, is cut and
/// the frame round it stays at Qt's size. The rows' natural height is kept for the next pass
/// ([`keep_rows`]).
fn qt_rows<R>(
    ui: &mut egui::Ui,
    popup: egui::Id,
    QtList { inside, scrolls }: QtList,
    show: impl FnOnce(&mut egui::Ui, egui::ScrollArea) -> egui::scroll_area::ScrollAreaOutput<R>,
) -> R {
    let (_, room) = ui.allocate_space(inside);
    let place = egui::UiBuilder::new().max_rect(room).layout(*ui.layout());
    let mut child = ui.new_child(place);
    child.set_clip_rect(room.intersect(ui.clip_rect()));
    let area = egui::ScrollArea::vertical()
        .scroll([false, scrolls])
        .max_height(inside.y)
        .min_scrolled_height(inside.y)
        .auto_shrink([false, false]);
    let out = show(&mut child, area);
    keep_rows(ui.ctx(), popup, out.content_size);
    out.inner
}

/// `modifier`, its popup's own frame then emptied, no fill, line, shadow or margin: the list
/// of egui's `ComboBox`, which egui lays at least as wide as the drop-down, draws its frame
/// inside it at Qt's size ([`qt_list_inside`]).
fn unframed(modifier: egui::style::StyleModifier) -> egui::style::StyleModifier {
    egui::style::StyleModifier::new(move |style| {
        modifier.apply(style);
        style.visuals.window_fill = egui::Color32::TRANSPARENT;
        style.visuals.window_stroke = egui::Stroke::NONE;
        style.visuals.popup_shadow = egui::Shadow::NONE;
        style.spacing.menu_margin = egui::Margin::ZERO;
    })
}

/// `rows` rows of `row`, where that is finite.
fn rows_height(rows: u32, row: f32) -> Option<f32> {
    let height = f64::from(rows) * f64::from(row);
    (height.is_finite() && height > 0.0).then_some(height as f32)
}

/// A line of text in `list`'s style, as [`shown_height`] says.
fn line(ui: &egui::Ui, list: &egui::Style) -> f32 {
    let font = list
        .override_font_id
        .clone()
        .unwrap_or_else(|| egui::TextStyle::Body.resolve(list));
    let ppp = ui.ctx().pixels_per_point();
    let line = ui.fonts_mut(|f| f.row_height(&font)) + list.spacing.extra_text_line_spacing;
    (line * ppp).round() / ppp
}

/// Where [`row`] keeps the open list `popup`'s [`Current`].
fn current_key(popup: egui::Id) -> egui::Id {
    popup.with("native_theme_egui_widgets::combo_box::Current")
}

/// Where a drop-down keeps whether it had the focus before its list `popup` opened.
fn focused_key(popup: egui::Id) -> egui::Id {
    popup.with("native_theme_egui_widgets::combo_box::focused")
}

/// An open list's current row, by its number, and its rows of the last pass and of this one.
#[derive(Clone, Debug, Default)]
struct Current {
    /// `None` until the pointer or a key has moved it: the chosen row.
    row: Option<usize>,
    /// The row that had the focus in the last pass.
    focused: Option<usize>,
    /// The chosen row of a drop-down that knows its rows, in the last pass.
    of: Option<egui::Id>,
    /// Its rows in the last pass, each by what makes it the same item (`items::Item::id`).
    items: Vec<egui::Id>,
    rows: Vec<egui::Id>,
    seen: Vec<egui::Id>,
    pass: u64,
    /// Where the pointer stood when a key moved the row, which the pointer takes over once it
    /// has moved.
    led: Option<Option<egui::Pos2>>,
    /// The current row is to be scrolled into view.
    reveal: bool,
}

impl Current {
    /// A list just opened: at the chosen row, in view.
    fn opened() -> Self {
        Self {
            reveal: true,
            ..Self::default()
        }
    }

    /// Whether the row drawn last is the current one, `selected` whether it is the chosen one.
    fn is_last(&self, selected: bool) -> bool {
        self.row
            .map_or(selected, |row| row.checked_add(1) == Some(self.seen.len()))
    }

    /// A key moves the row to `row` before the rows of pass `pass` are drawn, the pointer at
    /// `pointer`.
    fn go(&mut self, row: Option<usize>, pointer: Option<egui::Pos2>, pass: u64) {
        self.row = row;
        self.led = Some(pointer);
        self.reveal = true;
        self.pass = self.pass.max(pass.saturating_sub(1));
    }
}

/// The text of a row of the open list at `state`: `combo_box.item_label(state)` alone, no list
/// view's label under it (kde-more.md K862: the popup's rows are no list view's); where it
/// states nothing, egui's own text.
pub(crate) fn item_label(r: &NtResolvedTheme, state: WidgetState) -> TextStyle {
    r.combo_box.item_label(state)
}

/// The look of a row of the open list in one state ([`row`]): each value where the theme states
/// it, the list cell's own otherwise.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct RowLook {
    pub(crate) fill: Option<egui::Color32>,
    pub(crate) line: Option<egui::Color32>,
    pub(crate) width: Option<f32>,
    pub(crate) radius: Option<f32>,
    pub(crate) text: Option<egui::Color32>,
}

impl RowLook {
    /// The row at `state`: `combo_box.item(state)` alone, each property where it states it, no
    /// list view's row, highlight or label under it (kde-more.md K862: the popup's rows are no
    /// list view's); the text [`item_label`]'s. A fill egui cannot paint is a note in
    /// `unmapped`.
    pub(crate) fn of(r: &NtResolvedTheme, state: WidgetState, unmapped: &mut Vec<Note>) -> Self {
        let item = r.combo_box.item(state);
        let stated = |bit: PartStated| item.stated.contains(bit);
        let fill = stated(PartStated::FILL)
            .then(|| reads::fill(&item, item_home(state), unmapped))
            .flatten();
        let stroke = stated(PartStated::STROKE);
        Self {
            fill,
            line: stroke
                .then(|| reads::stroke_color_of(&item))
                .flatten()
                .map(|line| stroke_color_over(&item, line, fill)),
            width: stroke
                .then(|| reads::stroke_width_of(&item))
                .flatten()
                .and_then(scope::length),
            radius: stated(PartStated::CORNERS)
                .then(|| reads::radius_of(&item))
                .flatten(),
            text: reads::text_color_of(&item_label(r, state)),
        }
    }

    /// Lay the look over every state's visuals of `v`, and over the chosen row's
    /// (`selection.bg_fill`, `selection.stroke`'s colour), so that the row shows it in whatever
    /// state egui draws it.
    fn lay(self, v: &mut egui::Visuals) {
        for w in [
            &mut v.widgets.inactive,
            &mut v.widgets.hovered,
            &mut v.widgets.active,
        ] {
            if let Some(fill) = self.fill {
                w.weak_bg_fill = fill;
                w.bg_fill = fill;
            }
            if let Some(line) = self.line {
                w.bg_stroke.color = line;
            }
            if let Some(width) = self.width {
                w.bg_stroke.width = width;
            }
            if let Some(radius) = self.radius {
                w.corner_radius = egui::CornerRadius::from(radius);
            }
            if let Some(text) = self.text {
                w.fg_stroke.color = text;
            }
        }
        if let Some(fill) = self.fill {
            v.selection.bg_fill = fill;
        }
        if let Some(text) = self.text {
            v.selection.stroke.color = text;
        }
    }
}

/// `combo_box.item(state).fill`'s home, for a fill egui cannot paint.
fn item_home(state: WidgetState) -> &'static str {
    if state.contains(WidgetState::SELECTED) {
        "combo_box.item(SELECTED).fill"
    } else if state.contains(WidgetState::DISABLED) {
        "combo_box.item(DISABLED).fill"
    } else if state.contains(WidgetState::PRESSED) {
        "combo_box.item(HOVER|PRESSED).fill"
    } else if state.contains(WidgetState::HOVER) {
        "combo_box.item(HOVER).fill"
    } else {
        "combo_box.item(NONE).fill"
    }
}

/// The fills of the open list's rows egui cannot paint ([`RowLook::of`]), in every state
/// [`row`] draws, where the theme states the list or its item.
pub(crate) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
    if one_current_row(r) {
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::HOVER | WidgetState::PRESSED,
            WidgetState::DISABLED,
        ] {
            let _ = RowLook::of(r, state, unmapped);
            if !lights_one_row(r) {
                let _ = RowLook::of(r, state | WidgetState::SELECTED, unmapped);
            }
        }
    }
    color::noted(r, unmapped);
    edit::noted(r, unmapped);
    if let Err(home) = field_margin(r) {
        unmapped.push(Note::unmapped(home));
    }
}

/// The drop-down's stated sides, from `combo_box`: its field's padding left and right, its
/// border's width, its arrow column's width (`arrow_area_width`) and the column's distance from
/// the field's trailing edge (`arrow_inset`), each `None` where the theme states none and egui's
/// own stays (the border's, the scope's resting outline's width; the inset, the border's).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Sides {
    pub(crate) inset: Option<f32>,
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
    /// field's stated stroke width is not finite. From right to left the theme states the sides
    /// for an arrow at the left; egui's `ComboBox` lays it at the right, the sides with it, and
    /// [`mirror`] puts both where they belong.
    pub(crate) fn of(r: &NtResolvedTheme) -> Option<Self> {
        let c = &r.combo_box;
        let field = c.field(WidgetState::NONE);
        let [_, right, _, left] = padding_of(&field);
        let (left, right) = if r.context.direction == Direction::Rtl {
            (right, left)
        } else {
            (left, right)
        };
        let border = match stroke_width_of(&field) {
            Some(width) => Some(scope::length(width)?),
            None => None,
        };
        Some(Self {
            inset: c.arrow_inset.and_then(scope::length),
            left: left.and_then(scope::length),
            right: right.and_then(scope::length),
            border,
            column: c.arrow_area_width.and_then(scope::length),
        })
    }

    /// Where the arrow's column is centred: the column `arrow_area_width` wide, at the button's
    /// right edge `arrow_inset` in (where unstated, inside its border) and the field's right
    /// padding — Breeze centres its arrow in its `MenuButton_IndicatorWidth` column
    /// (`docs/platform-facts.md` §2.24), its line of 1 in, not its 1.001 pen (K250). `edge` is
    /// the button's right edge and `border` the border's width. `None` where the theme states no
    /// right padding or column: egui's own place stands.
    fn column_centre(self, edge: f32, border: f32) -> Option<f32> {
        let (right, column) = (self.right?, self.column?);
        Some(edge - self.inset.unwrap_or(border) - right - 0.5 * column)
    }

    /// How far the label's room ends before the button's right edge: the arrow's column and the
    /// field's right padding, `arrow_inset` (where unstated, the border) from the edge. `None`
    /// where the theme states no right padding or column.
    fn column_room(self, border: f32) -> Option<f32> {
        Some(self.right? + self.inset.unwrap_or(border) + self.column?)
    }
}

/// The box egui lays a drop-down's arrow in under the installed theme, its width, and the spacing
/// it keeps before it: the `Role::ComboBox` scope's `icon_width` (`combo_box.chevron`'s size) and
/// `icon_spacing`. For the arrows of a field whose theme states no column for them.
pub(crate) fn arrow_box(ui: &egui::Ui) -> (f32, f32) {
    let mut style = (**ui.style()).clone();
    if let Some(own) = native_theme_egui::role_modifier(ui, Role::ComboBox, RoleVariant::Normal) {
        own.apply(&mut style);
    }
    (style.spacing.icon_width, style.spacing.icon_spacing)
}

/// The text field's padding with its line at the end the reading ends at, where an arrow stands
/// whose place the theme does not state; egui's `button_padding.x`, its `TextEdit`'s, where the
/// theme's cannot be laid.
pub(crate) fn field_end(ui: &egui::Ui, r: Option<&NtResolvedTheme>) -> f32 {
    let end = r.and_then(|r| {
        let margin = native_theme_egui::input_margin(r).ok()?;
        let rtl = r.context.direction == Direction::Rtl;
        Some(f32::from(if rtl { margin.left } else { margin.right }))
    });
    end.unwrap_or(ui.spacing().button_padding.x)
}

/// An open arrow in egui's arrow box (`egui/src/containers/combo_box.rs:472-486`, the box of
/// its `paint_default_icon`) of the stated arrow size, stroked in the colour `combo_box.chevron`
/// states for the state ([`Ink`]), else in the state's `fg_stroke`, at the resting one's width:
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
    (column_centre, (arrow, ink)): (Option<f32>, (Option<&Arrow>, Option<Ink>)),
) -> egui::Rect {
    let side = egui::vec2(rect.width() + grow, rect.height() + grow);
    let centre = egui::pos2(
        column_centre.unwrap_or(rect.right() - 0.5 * side.x),
        rect.center().y,
    );
    let place = egui::Rect::from_center_size(centre, side);
    let mut painter = ui.painter().clone();
    let width = ui.visuals().widgets.inactive.fg_stroke.width;
    let mut stroke = egui::Stroke::new(width, visuals.fg_stroke.color);
    if let Some(ink) = ink {
        stroke.color = ink.color;
        if let Some((_, before)) = fade::outer_fade(ui).filter(|_| ink.own_disabled) {
            painter.set_opacity(before);
        }
    }
    painter.add(match arrow {
        Some(arrow) => arrow.shape(ui.ctx(), place, 0.0, stroke),
        None => marks::chevron(place, 0.0, stroke),
    });
    place
}

/// The colour `combo_box.chevron` states for the arrow in one state.
#[derive(Clone, Copy)]
struct Ink {
    color: egui::Color32,
    /// Whether it is a disabled look of its own, which takes no fade over it.
    own_disabled: bool,
}

impl Ink {
    /// The arrow's of the drop-down `button` in `state`; `None` where `r` states no colour.
    fn of(
        ui: &egui::Ui,
        button: egui::Id,
        r: &NtResolvedTheme,
        state: WidgetState,
    ) -> Option<Self> {
        let look = |q: WidgetState| r.combo_box.chevron(q);
        let own = reads::icon(&look(state))?;
        let id = button.with("chevron");
        Some(Self {
            color: marks::color(ui.ctx(), id, r, state, look, own),
            own_disabled: !ui.is_enabled() && fade::own_disabled_icon(state, look),
        })
    }
}
