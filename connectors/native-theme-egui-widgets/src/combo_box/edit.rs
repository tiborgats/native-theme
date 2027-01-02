//! The editable drop-down: a text field with the drop-down's arrow and list.

use native_theme_egui::egui;
use native_theme_egui::native_theme::{
    CornerRadius, Corners, Direction, PartStated, PartStyle, ResolvedTheme as NtResolvedTheme,
    WidgetState,
};
use native_theme_egui::{
    NativeThemeUiExt as _, Note, Role, RoleVariant, ThemeAtlas, register_popup,
};

use super::items::{
    Item, ListKeys, close, closed_keys, grab, hold_focus, items, open_keys, opening, rows,
};
use super::pop_up::{PopUp, field_opens};
use super::{
    ComboBox, EndRoom, Sides, arrow_box, check, field_end, forget_rows, list_role, popup_id,
    q_combo_box, qt_list_inside, qt_rows, rows_width, shown_height,
};
use super::{gtk, win_ui};
use crate::field::{Field, cursor_at_end, cursor_at_start, select_all};
use crate::keyboard;
use crate::keys;
use crate::marks::{self, Arrow};
use crate::parts::Parts;
use crate::vectors::within;
use crate::{popups, reads, scope, small_parts};

/// What an editable drop-down answers ([`ComboBox::show_editable`]).
#[derive(Clone, Debug)]
#[must_use]
pub struct Edited {
    /// The text field's; `changed()` where the text changed in this pass, by typing or by a
    /// choice.
    pub response: egui::Response,
    /// Enter was pressed in the field with the list closed: the text stands as typed. The key
    /// is not used, so a dialog's default button takes it too.
    pub activated: bool,
}

impl ComboBox {
    /// Show the drop-down as a text field whose text the list's rows fill in, `len` rows of
    /// `get`: `text` may be any text, not a row's alone. It is `input.field`'s frame with
    /// `combo_box.edit_chevron` in its arrow's column, and the list [`Self::show_index`] shows; as
    /// wide as that drop-down ([`Self::width`]), without rows egui's `Spacing::text_edit_width`;
    /// `combo_box.edit_height` high where the theme states it (kde-breeze: the whole
    /// `QComboBox`, not the text field's height, kde-more.md K254), else as high as the text field.
    /// The corners `combo_box.edit_field` states, else `combo_box.field`'s, are the frame's, its
    /// focus rings' and, at the end, those of an arrow's box there that states none of its own.
    ///
    /// Closed, Up and Page Up take the row before, Down and Page Down the next, and Alt+Down and
    /// F4 open the list, whose keys are [`Self::show_index`]'s, where the installed theme states
    /// `combo_box.interaction` `QComboBox`; where it states none, a press on the arrow opens the
    /// list and one on a row chooses it, and the keys are the text field's. Under `NsPopUpButton`
    /// Down opens the closed list, Option+Down does nothing (F2I-5.2), and of the open one's keys
    /// Space and the letters are the field's; a text typed there that is no row's leaves no row
    /// current, and Enter then closes the list and keeps it. Under `WinUiComboBox` Down, Up, with
    /// Alt too, and F4 open it, a typed letter completes the text with the first row that begins
    /// so, the added part selected, which an undo and a paste do not, and Escape brings back the
    /// text the field took the focus with, or the one Enter, a row, the wheel or the application
    /// gave it since (windows.md E58), with the list open too, where what was typed before the
    /// opening and not taken does not come back (E121); a text taken that is no row's leaves no row
    /// chosen, and one that is empty or of spaces is not taken, the text before it coming back. In
    /// the open list Up, Down and the page keys write their row into the text, F4, Tab and Enter
    /// close with it, [`Edited::activated`] telling the Enter on a text that is no row's (E104,
    /// E106). Another text written in place of the field's is selected (E121), and a click on the
    /// arrow, which opens the list and closes it at its release, takes the focus to the field, all
    /// of its text selected, or with a finger the cursor at its end (W-127). Under `GtkDropDown`
    /// (GN-92.22 to GN-92.35) the press takes the focus to the arrow and the release on it opens the
    /// list, the focus on its first enabled row, which alone is marked, as the pointer's, whatever is
    /// chosen, among which Up and Down then move it, stopping at the ends, and Enter chooses; a row
    /// is taken at the press; a press of the left button or of a finger beside the list, on the
    /// arrow too, closes it and does nothing else, another button's closes it and goes on; as the
    /// list closes the focus goes to the field, all of its text selected. Alt+Down opens the closed
    /// list, from the text or the arrow, which is the Tab stop after the text and which Space and
    /// Enter open it from too; Up and Down take the word before or after, past disabled rows and no
    /// farther than the ends, Page Up and Page Down the first and the last, as Home and End do on
    /// the arrow, and F4 does nothing. A text typed is no row's, one that equals a row's too, and
    /// an empty one: Down then takes the first word and Up the last; one the application sets is
    /// the row's it equals. Where the theme states `combo_box.edit_arrow_focus` the arrow and the
    /// text have a ring each, the arrow's after a press too where a key was pressed last before it.
    /// [`Self::selected_text`], [`Self::selected_image`] and [`Self::truncate`] do nothing here.
    /// Without an atlas the field
    /// and the list are in egui's own look.
    pub fn show_editable<T: Into<Item>>(
        self,
        ui: &mut egui::Ui,
        text: &mut String,
        len: usize,
        get: impl Fn(usize) -> T,
    ) -> Edited {
        let atlas = ThemeAtlas::from_ctx(ui.ctx());
        let r = atlas.as_ref().and_then(|atlas| atlas.resolved(ui.ctx()));
        let ctx = ui.ctx().clone();
        let items = items(len, get);
        let id = ui.make_persistent_id(egui::IdSalt::new(self.id_salt));
        let popup = popup_id(id);
        let enabled = self.enabled && ui.is_enabled();

        // the row a key moves on from: the text's, else the one chosen last, but under AppKit's
        // and GTK's models, where a typed text that is no row's leaves none chosen (F2I-5.2,
        // GN-92.27), under GTK's one that is a row's too (GN-92.32)
        let key = id.with("native_theme_egui_widgets::combo_box::chosen");
        let model = r.and_then(PopUp::of);
        let typed_key = id.with("native_theme_egui_widgets::combo_box::typed");
        let mut by_typing = model == Some(PopUp::Gtk)
            && ctx.data(|d| d.get_temp::<String>(typed_key)).as_ref() == Some(&*text);
        let mut chosen = items
            .iter()
            .position(|item| item.text == *text)
            .filter(|_| !by_typing)
            .or_else(|| {
                let last: Option<usize> = ctx.data(|d| d.get_temp(key));
                last.filter(|_| !matches!(model, Some(PopUp::AppKit | PopUp::Gtk)))
            });
        let of_a_row = |text: &str| items.iter().any(|item| item.text == text);
        let before = text.clone();
        let was_open = egui::Popup::is_id_open(&ctx, popup);
        let mut picked = None;
        let mut passed = false;
        let qt = r.is_some_and(q_combo_box);
        let app_kit = model == Some(PopUp::AppKit);
        // a press beside GTK's open list has closed it before this pass (GN-92.24)
        let was_shut = model == Some(PopUp::Gtk) && gtk::was_shut(&ctx, popup);
        let mut stepped = false;
        let keyed = qt || app_kit;
        let focused = ctx.memory(|m| m.has_focus(id));
        // under WinUI's model ([`win_ui`]): the Tab that closed the list, which takes the focus
        // on, and the text that Escape brings back
        let mut leaves = false;
        if model == Some(PopUp::WinUi) && win_ui::follow(&ctx, id, text) {
            chosen = chosen.filter(|_| of_a_row(text));
        }
        if was_open && !enabled {
            egui::Popup::close_id(&ctx, popup);
        } else if was_open && model == Some(PopUp::WinUi) {
            let done = win_ui::field_open(&ctx, popup, &items, (chosen, text.as_str()));
            picked = done.row;
            leaves = done.leaves;
            if done.back {
                keyboard::use_up(&ctx, id, egui::Key::Escape);
            }
            if let Some(back) = win_ui::back(&ctx, id).filter(|_| done.back) {
                win_ui::write(&ctx, id, text, &back);
                chosen = items.iter().position(|item| item.text == *text);
            }
            if done.closed {
                egui::Popup::close_id(&ctx, popup);
            }
        } else if enabled && focused && model == Some(PopUp::WinUi) {
            if let Some(back) = win_ui::reverted(&ctx, id, text) {
                win_ui::write(&ctx, id, text, &back);
                chosen = items.iter().position(|item| item.text == *text);
            }
            if win_ui::opens(&ctx, true) && !items.is_empty() {
                egui::Popup::open_id(&ctx, popup);
            }
            let row = win_ui::turned(ui, id, &items, chosen);
            picked = row.filter(|_| row != chosen);
        } else if was_open && keyed {
            hold_focus(&ctx, id);
            let whose = if qt {
                ListKeys::Qt
            } else {
                ListKeys::AppKitField(text.as_str())
            };
            let done = open_keys(&ctx, popup, &items, chosen, whose);
            if qt {
                grab(&ctx, done.passed);
            }
            passed = done.passed;
            picked = done.chosen;
            if done.closed {
                egui::Popup::close_id(&ctx, popup);
            }
        } else if enabled && qt && ctx.memory(|m| m.has_focus(id)) {
            picked = closed_keys(&ctx, &items, chosen, true);
            if opening(&ctx) && !items.is_empty() {
                egui::Popup::open_id(&ctx, popup);
            }
        } else if enabled
            && app_kit
            && ctx.memory(|m| m.has_focus(id))
            && field_opens(&ctx)
            && !items.is_empty()
        {
            egui::Popup::open_id(&ctx, popup);
        } else if was_open && model == Some(PopUp::Gtk) {
            gtk::field_open(&ctx, popup, &items);
        } else if enabled
            && model == Some(PopUp::Gtk)
            && ctx.memory(|m| m.has_focus(id) || m.has_focus(arrow_of(id)))
        {
            let on_arrow = !focused;
            if on_arrow {
                PopUp::Gtk.keep_focus(&ctx, arrow_of(id));
            }
            let (row, opens) = gtk::closed(&ctx, &items, chosen, on_arrow);
            (picked, stepped) = (row, row.is_some());
            if opens && !items.is_empty() {
                gtk::opens(&ctx, popup, &items);
                egui::Popup::open_id(&ctx, popup);
            }
        }
        let take = |picked: Option<usize>, chosen: &mut Option<usize>, text: &mut String| {
            if let Some((row, item)) = picked.and_then(|row| Some((row, items.get(row)?))) {
                *chosen = Some(row);
                if model == Some(PopUp::WinUi) {
                    win_ui::write(&ctx, id, text, &item.text);
                } else {
                    text.clone_from(&item.text);
                    cursor_at_end(&ctx, id, text);
                }
            }
        };
        take(picked, &mut chosen, text);
        if stepped {
            cursor_at_start(&ctx, id);
            by_typing = false;
        }
        // a letter typed in this pass, which completes the text under WinUI's model
        let typed = model == Some(PopUp::WinUi) && ui.input(|i| win_ui::types(&i.events));
        let taken = text.clone();

        let column = Column::of(ui, r);
        let trailing = column.distance + column.width + column.gap;
        let width = self.width.or_else(|| {
            let mut style = (**ui.style()).clone();
            if let Some(own) =
                native_theme_egui::role_modifier(ui, Role::ComboBox, RoleVariant::Normal)
            {
                own.apply(&mut style);
            }
            let rows: Vec<String> = items.iter().map(|item| item.text.clone()).collect();
            // the text field's line and padding before the text
            let end = r.and_then(|r| {
                let margin = native_theme_egui::input_margin(r).ok()?;
                let rtl = r.context.direction == Direction::Rtl;
                let leading = if rtl { margin.right } else { margin.left };
                let leading = Some(f32::from(leading));
                // an arrow's part of its own is wider than the plain drop-down's arrow
                let part = r.combo_box.edit_arrow_focus.is_some().then(|| EndRoom {
                    room: trailing.ceil(),
                    leading,
                });
                EndRoom::of(r, leading).or(part)
            });
            rows_width(ui, &style, (r.and_then(Sides::of), end), &rows)
        });
        let field = Field {
            id,
            width: Some(width.unwrap_or(ui.spacing().text_edit_width)),
            enabled: self.enabled,
            trailing,
            bare: None,
            // the whole widget, which an editable combo box's field is (kde-more.md K254)
            least: r
                .and_then(|r| r.combo_box.edit_height)
                .and_then(scope::length),
            corners: r.and_then(field_corners),
            // GN-23 and F2I-1.7; under WinUI's the field takes its text back (E58)
            escape: model.is_some(),
        };
        let mut arrow = None;
        let first = crate::text::next_shape(ui);
        let mut show = || {
            field.show(ui, text, &[], |ui, field, words| {
                // the editable combo box's ring, not the text field's (kde-more.md K948)
                native_theme_egui::ring_as_editable_combo_box(ui);
                let column = column.place(field.rect, r);
                if model == Some(PopUp::Gtk) {
                    ring_parts(ui, r, id, (field.rect, column));
                }
                let mut parts = Parts::default();
                parts.push("text", words);
                parts.push("arrow", column);
                parts.store(ui.ctx(), id);
                let boxes = (field.rect, column);
                arrow = Some(draw_arrow(ui, r, id, boxes, items.is_empty()));
            })
        };
        let surrenders = ctx.options(|o| o.input_options.surrender_focus_on);
        if model == Some(PopUp::Gtk) && gtk::let_go(&ctx, popup) {
            ctx.options_mut(|o| {
                o.input_options.surrender_focus_on = egui::SurrenderFocusOn::Never;
            });
        }
        // the Enter that chose a row in the list is not the field's
        let (mut response, _) = if passed {
            keys::passing_enter(&ctx, show)
        } else {
            show()
        };
        ctx.options_mut(|o| o.input_options.surrender_focus_on = surrenders);
        // the box, its frame the whole widget, cut to the widget's device pixels (K254, K413)
        crate::field::cut_to_widget(ui, first, response.rect);
        if keyed && egui::Popup::is_id_open(&ctx, popup) {
            hold_focus(&ctx, id);
        }
        let activated = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        // GTK's Return changes nothing in the field either (GN-92.33)
        if activated && (qt || matches!(model, Some(PopUp::WinUi | PopUp::Gtk))) {
            ctx.memory_mut(|m| m.request_focus(id));
        }
        if model == Some(PopUp::Gtk) && response.changed() {
            by_typing = true;
            chosen = None;
        }
        if typed && *text != taken {
            win_ui::complete(&ctx, id, &items, text);
        }
        if typed {
            let row = items.iter().position(|item| item.text == *text);
            // a typed text that is no row's leaves none chosen in the open list (E123)
            chosen = row.or(chosen.filter(|_| !was_open));
        }

        // where the open list was drawn
        let mut listed = None;
        if let Some(arrow) = arrow.filter(|_| enabled) {
            let pressed =
                arrow.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_pressed());
            match model {
                Some(PopUp::Gtk) => {
                    if pressed {
                        arrow.request_focus();
                        native_theme_egui::focus_as_before_press(&ctx, arrow.id);
                    }
                    // a press drawn off the arrow and back is no click of egui's (GN-92.34)
                    let drawn = arrow.drag_stopped_by(egui::PointerButton::Primary)
                        && ui
                            .input(|i| i.pointer.latest_pos())
                            .is_some_and(|at| arrow.rect.contains(at));
                    if !was_open && (arrow.clicked() || drawn) {
                        gtk::opens(&ctx, popup, &items);
                        if !arrow.clicked() {
                            egui::Popup::open_id(&ctx, popup);
                        }
                    }
                }
                Some(PopUp::WinUi) => {
                    if arrow.clicked() {
                        win_ui::arrow_clicked(&ctx, id, text);
                    } else if pressed && focused {
                        // egui takes it away where its focus goes at a press elsewhere
                        ctx.memory_mut(|m| m.request_focus(id));
                    }
                }
                _ if keyed && (pressed || arrow.clicked()) => {
                    ctx.memory_mut(|m| m.request_focus(id));
                }
                // no model stated: the arrow keys go to the rows as egui's do, not to the text
                _ => {}
            }
            let modifier = self.popup_style.or_else(|| {
                native_theme_egui::role_modifier(ui, list_role(r), RoleVariant::Normal)
                    .map(|list| scope::with_stated_edge_fade(ui.ctx(), list))
            });
            let list_style = modifier.as_ref().map(|modifier| {
                let mut style = (*ctx.global_style()).clone();
                modifier.apply(&mut style);
                style
            });
            let height = r
                .zip(list_style.as_ref())
                .and_then(|(r, style)| {
                    check::rows_within(Some(r), style, shown_height(ui, style, r, None))
                })
                .unwrap_or(ui.spacing().combo_height);
            // the list's room round the field, or round a plain box's field in the same widget
            // where the theme states it so (K909, K981)
            let plain = r
                .filter(|r| r.combo_box.edit_list_as_plain == Some(true))
                .and_then(|r| super::field_margin(r).ok());
            let plain = plain.unwrap_or(egui::Margin::ZERO);
            let room = super::list_place::Room::of(r);
            let width = room.width(within(response.rect, plain).width());
            let anchor = room.round(within(response.interact_rect, plain));
            let anchor = ctx
                .layer_transform_to_global(response.layer_id)
                .map_or(anchor, |moved| moved.mul_rect(anchor));
            // below scale 1 the list is laid at Qt's size (K410), the field's width asked
            let inside = list_style.as_ref().and_then(|style| {
                let margin = egui::Frame::popup(style).total_margin().sum();
                let asked = (margin, width, height);
                qt_list_inside(&ctx, r, popup, asked)
            });
            let mut list = egui::Popup::menu(&arrow)
                .id(popup)
                .anchor(anchor)
                .anchor_widget(id)
                .width(width);
            if let Some(modifier) = modifier {
                list = list.style(modifier);
            }
            let laid = list.get_popup_rect();
            let clicked = list.show(|ui| {
                register_popup(ui, Role::ComboBoxList);
                popups::no_menu(ui.ctx(), popup);
                if let Some(model) = model {
                    model.own_beside(ui, id);
                }
                let list = |ui: &mut egui::Ui, area: egui::ScrollArea| {
                    ui.native_scroll(area, true, |ui| {
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                        rows(ui, &items, chosen, (keyed, true))
                    })
                };
                match inside {
                    Some(inside) => qt_rows(ui, popup, inside, list),
                    None => {
                        ui.set_min_width(ui.available_width());
                        list(ui, egui::ScrollArea::vertical().max_height(height)).inner
                    }
                }
            });
            listed = clicked.as_ref().map(|out| out.response.rect);
            if let Some((out, laid)) = clicked.as_ref().zip(laid) {
                // on whole device pixels as KDE's Qt puts a popup on X11 (K558)
                let layer = out.response.layer_id;
                native_theme_egui::place_popup(&ctx, layer, response.layer_id, laid.min);
            }
            let clicked = clicked.and_then(|out| out.inner);
            take(clicked, &mut chosen, text);
            if clicked.is_some() && model == Some(PopUp::Gtk) {
                // egui closes it at a pointer's click alone, and Enter chooses a row too (GN-86.2),
                // and the press (GN-92.29)
                egui::Popup::close_id(&ctx, popup);
                by_typing = false;
                if ui.input(|i| i.pointer.any_down()) {
                    gtk::taken_at_press(&ctx, popup);
                }
            }
        }
        ctx.data_mut(|d| {
            if by_typing {
                d.insert_temp(typed_key, text.clone());
            } else {
                d.remove::<String>(typed_key);
            }
        });
        let open = egui::Popup::is_id_open(&ctx, popup);
        if let Some(rect) = listed.filter(|_| open) {
            // a press beside it closes GTK's list and reaches nothing else (GN-92.24, GN-92.25)
            let role = Role::ComboBoxList;
            let _ = native_theme_egui::consume_outside_press(&ctx, popup, rect, role);
        }
        if model == Some(PopUp::Gtk) {
            gtk::keep_shown(&ctx, popup, open);
        }
        if (was_open || was_shut) && !open {
            if keyed {
                close(&ctx, id);
            }
            if let Some(model) = model.filter(|_| !leaves) {
                model.closed(&ctx, id);
            }
            let held = ctx.memory(|m| m.focused());
            let its = held.is_none_or(|held| held == id || held == arrow_of(id));
            // a click in the text has put the cursor there
            if model == Some(PopUp::Gtk) && its && !response.clicked() {
                select_all(&ctx, id, text);
            }
        }
        if !open {
            forget_rows(&ctx, popup);
        }
        if model == Some(PopUp::WinUi) && !open {
            // closed, a row is picked by the wheel alone, which is a choice as the list's (E61)
            if was_open || picked.is_some() || activated || !focused {
                win_ui::take_text(&ctx, id, text);
                // a text taken that is no row's leaves none chosen, as WinUI's custom value does
                chosen = chosen.filter(|_| of_a_row(text));
            }
        }
        if model == Some(PopUp::WinUi) {
            win_ui::leave_text(&ctx, id, text);
        }
        ctx.data_mut(|d| match chosen {
            Some(row) => {
                d.insert_temp(key, row);
            }
            None => d.remove::<usize>(key),
        });
        let _ = ctx.accesskit_node_builder(id, |node| {
            node.set_role(egui::accesskit::Role::EditableComboBox);
            node.set_expanded(open);
        });
        let changed = *text != before;
        response.flags.set(egui::response::Flags::CHANGED, changed);
        if changed {
            // a choice in the list comes after the field was drawn
            ctx.request_repaint();
        }
        Edited {
            response,
            activated,
        }
    }
}

/// The corners `part` states.
fn stated_corners(part: &PartStyle) -> Option<Corners> {
    let stated = part.stated.contains(PartStated::CORNERS);
    stated.then_some(part.corners)
}

/// The corners of the field: `combo_box.edit_field`'s where it states them, else the plain
/// drop-down's (`combo_box.field`, macOS 15's `NSComboBox`, `combo_box.edit_field`'s doc); `None`
/// where neither does, which keeps the text field's.
fn field_corners(r: &NtResolvedTheme) -> Option<Corners> {
    let (edit, plain) = (
        r.combo_box.edit_field(WidgetState::NONE),
        r.combo_box.field(WidgetState::NONE),
    );
    stated_corners(&edit).or_else(|| stated_corners(&plain))
}

/// The box `end` behind the arrow with the corners [`field_corners`] at the field's trailing end,
/// the left one from right to left (`rtl`), and square ones at the text, where `end` states none
/// of its own and stands at that end, no margin between.
fn ended(end: PartStyle, r: &NtResolvedTheme, rtl: bool) -> PartStyle {
    let [top, right, bottom, left] = small_parts::margin(&end).map(Option::unwrap_or_default);
    let beside = if rtl { left } else { right };
    if end.stated.contains(PartStated::CORNERS) || [top, beside, bottom] != [0.0; 3] {
        return end;
    }
    let Some(corners) = field_corners(r) else {
        return end;
    };
    let whole = reads::with_corners(PartStyle::default(), Some(corners));
    let Some([top_left, top_right, bottom_right, bottom_left]) =
        native_theme_egui::corners_of(&whole)
    else {
        return end;
    };
    let radius = if rtl {
        CornerRadius::PerCorner {
            top_left,
            top_right: 0.0,
            bottom_right: 0.0,
            bottom_left,
        }
    } else {
        CornerRadius::PerCorner {
            top_left: 0.0,
            top_right,
            bottom_right,
            bottom_left: 0.0,
        }
    };
    reads::with_corners(end, Some(Corners { radius, ..corners }))
}

/// The column the arrow stands in, at the field's trailing end: `combo_box.arrow_area_width`
/// wide, `combo_box.edit_arrow_inset` from the edge
/// (`docs/todo_v0.8.3_correct-values-facts/kde-more.md` K250, K160), else where the plain
/// drop-down's ends ([`Sides`]), else as wide as the plain drop-down's arrow ([`arrow_box`]) with
/// egui's spacing before it, at the drop-down's padding, or the field's where it states none
/// ([`field_end`]). An arrow with a ring of its own (`combo_box.edit_arrow_focus`) has that
/// padding on both its sides, its part of the field (gnome-rows.md GN-92.28), and the field's
/// before it.
#[derive(Clone, Copy, Debug)]
struct Column {
    distance: f32,
    width: f32,
    /// The room kept between the text and the column: none where the theme states the column.
    gap: f32,
}

impl Column {
    fn of(ui: &egui::Ui, r: Option<&NtResolvedTheme>) -> Self {
        let field = r.and_then(|r| {
            let c = &r.combo_box;
            Some(Self {
                distance: c.edit_arrow_inset.and_then(scope::length)?,
                width: c.arrow_area_width.and_then(scope::length)?,
                gap: 0.0,
            })
        });
        let own = || {
            let sides = r.and_then(Sides::of);
            let end = sides.and_then(|s| Some(s.right? + s.border.unwrap_or_default()));
            let distance = end.unwrap_or_else(|| field_end(ui, r));
            let (width, gap) = arrow_box(ui);
            let alone = r.is_some_and(|r| r.combo_box.edit_arrow_focus.is_some());
            match sides.and_then(|sides| sides.column) {
                Some(width) => Self {
                    distance,
                    width,
                    gap: 0.0,
                },
                None if alone => Self {
                    distance: 0.0,
                    width: distance + width + distance,
                    gap: field_end(ui, r),
                },
                None => Self {
                    distance,
                    width,
                    gap,
                },
            }
        };
        field.unwrap_or_else(own)
    }

    /// Its place in `field`, all of the height.
    fn place(self, field: egui::Rect, r: Option<&NtResolvedTheme>) -> egui::Rect {
        let rtl = r.is_some_and(|r| r.context.direction == Direction::Rtl);
        let across = if rtl {
            let left = field.left() + self.distance;
            egui::Rangef::new(left, left + self.width)
        } else {
            let right = field.right() - self.distance;
            egui::Rangef::new(right - self.width, right)
        };
        egui::Rect::from_x_y_ranges(across, field.y_range())
    }
}

/// The id of the arrow of the field `field`.
pub(super) fn arrow_of(field: egui::Id) -> egui::Id {
    field.with("arrow")
}

/// Names for the focus rings of GTK's editable drop-down the parts of its `frame` they go round:
/// the arrow's from the inner edge of its `column` to the frame's end and the text's, the rest,
/// each with square corners where the two meet, where the theme rings the arrow alone
/// (`combo_box.edit_arrow_focus`, GN-92.28); else one for both, the whole frame.
fn ring_parts(
    ui: &egui::Ui,
    r: Option<&NtResolvedTheme>,
    field: egui::Id,
    (frame, column): (egui::Rect, egui::Rect),
) {
    let corners = ui.visuals().widgets.active.corner_radius;
    let named = |id, rect, corners| {
        native_theme_egui::register_focus_shape(ui.ctx(), id, rect, corners);
    };
    let Some(r) = r.filter(|r| r.combo_box.edit_arrow_focus.is_some()) else {
        named(arrow_of(field), frame, corners);
        return;
    };
    let left = egui::CornerRadius {
        ne: 0,
        se: 0,
        ..corners
    };
    let right = egui::CornerRadius {
        nw: 0,
        sw: 0,
        ..corners
    };
    if r.context.direction == Direction::Rtl {
        named(field, frame.with_min_x(column.right()), right);
        named(arrow_of(field), frame.with_max_x(column.right()), left);
    } else {
        named(field, frame.with_max_x(column.left()), left);
        named(arrow_of(field), frame.with_min_x(column.left()), right);
    }
}

/// The arrow of the field `field`, whose whole box is `frame`, in the middle of `column`, in its
/// look under the pointer where the pointer is on it, and its disabled one where the field is
/// disabled or the list is `empty`; its size and its pen the plain drop-down's
/// (`combo_box.chevron`) where the theme states none for it. Behind it
/// `combo_box.edit_arrow_button` at the frame's end where the theme states it (windows-rows.md
/// W-129, gnome-rows.md GN-92.28), asked with [`WidgetState::OPEN`] while the list is open, else
/// `combo_box.arrow_button`.
fn draw_arrow(
    ui: &egui::Ui,
    r: Option<&NtResolvedTheme>,
    field: egui::Id,
    (frame, column): (egui::Rect, egui::Rect),
    empty: bool,
) -> egui::Response {
    let id = arrow_of(field);
    let sense = if empty {
        egui::Sense::hover()
    } else {
        // the drags too, which egui gives the field under it else: a press on the arrow would put
        // the cursor there under every model and a move after it select the text
        let pressed = egui::Sense::CLICK | egui::Sense::DRAG;
        // the Tab stop after the text under GTK's model alone (GN-92.26); egui takes the focus
        // away from what does not sense it
        if r.and_then(PopUp::of) == Some(PopUp::Gtk) {
            pressed | egui::Sense::FOCUSABLE
        } else {
            pressed
        }
    };
    let response = ui
        .interact(column, id, sense)
        .on_hover_cursor(egui::CursorIcon::Default);
    // one dragged counts as hovered wherever the pointer is
    let pointer = ui.input(|i| i.pointer.latest_pos());
    let over = !response.dragged() || pointer.is_some_and(|pos| column.contains(pos));
    let own = ui.visuals().widgets.inactive.fg_stroke;
    let shape = match r {
        Some(r) => {
            let state = if empty || !ui.is_enabled() {
                WidgetState::DISABLED
            } else if response.hovered() && over {
                WidgetState::HOVER
            } else {
                WidgetState::NONE
            };
            let look = |state: WidgetState| r.combo_box.edit_chevron(state);
            let color = marks::color(ui.ctx(), id, r, state, look, own.color);
            let stroke = egui::Stroke::new(own.width, color);
            let plain = Arrow::of(r, &r.combo_box.chevron(WidgetState::NONE));
            let mut at = state;
            if !at.contains(WidgetState::DISABLED) {
                if ui.ctx().memory(|m| m.has_focus(field)) {
                    at |= WidgetState::FOCUSED;
                }
                if at.contains(WidgetState::HOVER) && response.is_pointer_button_down_on() {
                    at |= WidgetState::PRESSED;
                }
                if egui::Popup::is_id_open(ui.ctx(), popup_id(field)) {
                    at |= WidgetState::OPEN;
                }
            }
            let end = r.combo_box.edit_arrow_button(at);
            let rtl = r.context.direction == Direction::Rtl;
            let boxed = if !end.stated.is_empty() {
                if let Some(place) = small_parts::end_area(&end, frame, rtl) {
                    let end = |q: WidgetState| ended(r.combo_box.edit_arrow_button(q), r, rtl);
                    small_parts::paint(ui, place, at, end);
                }
                None
            } else {
                // the same box behind it as the pop-up button's, `marks.arrow` in its middle
                let area = r.combo_box.arrow_button(state);
                let boxed = small_parts::arrow_button(&area, column.x_range(), column, false);
                if let Some(boxed) = boxed {
                    small_parts::paint(ui, boxed, state, |q| r.combo_box.arrow_button(q));
                }
                boxed
            };
            Arrow::of(r, &look(WidgetState::NONE)).or(plain).shape(
                ui.ctx(),
                boxed.unwrap_or(column),
                0.0,
                stroke,
            )
        }
        None => {
            let box_ = egui::Vec2::splat(column.width());
            let place = egui::Rect::from_center_size(column.center(), box_);
            marks::chevron(place, 0.0, own)
        }
    };
    ui.painter().add(shape);
    response
}

/// A [`Note::Unmapped`] where `combo_box.edit_chevron` states a fade the arrow does not draw, and
/// where `combo_box.edit_height` is stated as no length, so that the field is the text field's
/// height, or `combo_box.edit_field`'s corners as concentric ones, so that the field has the text
/// field's.
pub(super) fn noted(r: &NtResolvedTheme, unmapped: &mut Vec<Note>) {
    let arrow = r.combo_box.edit_chevron(WidgetState::NONE);
    marks::noted_fades(r, &arrow, "combo_box.edit_chevron(NONE).fades", unmapped);
    if r.combo_box
        .edit_height
        .is_some_and(|height| scope::length(height).is_none())
    {
        unmapped.push(Note::unmapped("combo_box.edit_height"));
    }
    let field = r.combo_box.edit_field(WidgetState::NONE);
    if stated_corners(&field).is_some() && reads::corner_radii(&field).is_none() {
        unmapped.push(Note::unmapped("combo_box.edit_field(NONE).corners"));
    }
}
