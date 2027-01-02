use std::sync::Arc;

use crate::atlas::carry_name_keys;
use crate::caret_typing::TypedCaret;
use crate::own_progress::OwnProgress;
use crate::own_slider::{OwnSliders, number_on_pixels};
use crate::plugin::{FieldKeys, ScopeLook, capped, record_scope, window_active};
use crate::popups::{register_entrance, register_popup};
use crate::style::egui_preset;
use crate::{Role, RoleVariant, Surface, ThemeAtlas};

mod sealed {
    pub trait Sealed {}
    impl Sealed for egui::Ui {}
}

/// Role scoping and frame recipes on an [`egui::Ui`], from the atlas installed in its
/// `Context` ([`ThemeAtlas::from_ctx`](crate::ThemeAtlas::from_ctx)), in the scheme `self.ctx().theme()` reports
/// (`egui/src/context.rs:2158`), for the window whose pass runs, active or not
/// ([`ThemeAtlas::resolved`](crate::ThemeAtlas::resolved)). Every method degrades to egui's own behaviour when no atlas
/// is installed; none panics and none returns an `Option`.
///
/// **Invariant, and it is not enforced by the seal:** a method name added here must exist
/// on neither `egui::Ui` nor `egui::Context`. Rust tries the receiver types in order — `Ui`,
/// `&Ui`, `&mut Ui`, then through `Deref` (`egui/src/ui.rs:92-99`) `Context`, `&Context` — and
/// at each step an inherent method beats a trait method, but the first step that has a match
/// wins. So a trait method taking `&mut self` silently rebinds every existing `ui.<name>()`
/// call of a `Context` method of that name, and a trait method taking `&self` every call of
/// an inherent `Ui` method of that name taking `&mut self`; where the inherent `Ui` method is
/// reached first, it shadows the new trait method instead (all three verified with a probe on
/// rustc 1.98.1). Spec §12.2 clause 6 carries the same rule.
pub trait NativeThemeUiExt: sealed::Sealed {
    /// Run `add_contents` in a child `Ui` styled for `role` in `variant`.
    ///
    /// Sugar over `ui.scope_builder(egui::UiBuilder::new().style(..), ..)`
    /// (`egui/src/ui.rs:2194`); a plain `ui.scope(..)` (`egui/src/ui.rs:2186`) when no atlas
    /// is installed. Every `TextStyle::Name` key of `self.style()` that the role style lacks
    /// is carried into the child, so an application's named text styles resolve inside the
    /// scope as outside it (`TextStyle::resolve` would panic on a missing one,
    /// `egui/src/style.rs:112-120`); the role's `Arc` is handed over as is when there is no
    /// such key; a copy is made only when there is one. A copy is also made when a text size
    /// of the style is above [`ThemeAtlas::text_size_cap`](crate::ThemeAtlas::text_size_cap),
    /// and the size lowered to it (M7-04).
    ///
    /// It also records, for this pass, the child `Ui`'s `unique_id` (`egui/src/ui.rs:357-359`)
    /// with the role style's `widgets.active.corner_radius`, so the focus ring around a widget
    /// inside it takes the role's corners: the plugin uses the innermost recorded `Ui` whose
    /// final rect contains the focused widget's `interact_rect` on its layer (spec §6.18).
    ///
    /// Where the theme states `input.interaction` `QLineEdit`, `GtkEntry` (gnome-rows.md GN-23)
    /// or `NsTextField` (macos-rows.md F2I-1.7; else egui's own field lets the
    /// focus go at Escape), in `Role::Input` a focused text field (a `TextEdit`) inside it
    /// keeps the focus at Escape, a text area (a field framed by
    /// [`text_area_frame`](crate::text_area_frame) in the pass) where the theme states
    /// `text_area.interaction` `QLineEdit` or `NsTextField` instead,
    /// with its text, cursor and selection, and the key passes on to what is around it, a
    /// dialog closing at it, as KDE's fields ignore Escape (kde-more.md K264); egui's own field
    /// lets the focus go. A field in a `ScrollArea` inside the scope counts too, scrolled out of
    /// view as well: what counts is that the scope's contents added it. So does a
    /// `DragValue` being typed in, which edits through a `TextEdit` of its own id: it stays in
    /// its text with the focus, as KDE's `QSpinBox` and `QDoubleSpinBox` ignore Escape
    /// (kde-more.md K270), where egui's own goes back to its number and, with
    /// `update_while_editing(false)`, drops the typed text; that text is set as the focus
    /// leaves, at a Tab, or as a `native-theme-egui-widgets` `Dialog` closes at the Escape, which
    /// lays its body out once more for it (with keyboard tracking off, K270's `QSpinBox` sets it
    /// so); egui's own `Modal` or `Window` closed at the Escape is no longer shown, and the text
    /// is dropped. The focus is
    /// kept, and an IME's composition goes on, but where the pass's input holds an arrow or Tab
    /// as well, or the field got the focus in the pass before: there egui lets the focus go and
    /// the field is given it again before the pass's widgets run, which interrupts the
    /// composition (on Android the soft keyboard hides and shows again). This needs the
    /// install plugin's `on_begin_pass`: an application that runs its passes with
    /// `Context::begin_pass` rather than `Context::run_ui` gets none, and there its field lets
    /// the focus go at Escape as egui's does. Under `NsTextField` Home and End without a modifier
    /// do not reach the focused field, whose caret stays (F2I-1.1; a text area's F2I-2.1).
    ///
    /// Three roles' scopes change what egui painted in them where its style has no slot for it,
    /// once the contents are added. In `Role::Input` the caret of the focused field answers the keys
    /// as the theme states it, a field of one line `input.caret_typing`, a text area
    /// `text_area.caret_typing`, where egui starts its blink again at a change alone. In
    /// `Role::Slider` egui's `Slider` and `RangeSlider` have `slider.thumb`'s fill and outline,
    /// which egui takes from the rail's and the text's, their rail in the middle of the number
    /// beside it, and that number's box a push button's corners and size. In `Role::ProgressBar`
    /// the arc egui's `ProgressBar::animate` turns in the end of the filled part, which no theme
    /// states, is taken away. A scope's style set by [`NativeThemeUiExt::native_set_style`] alone
    /// has none of it: it has no end to do it at.
    ///
    /// **Does not reach `Area`-based containers** (`Window`, `Popup`, `Tooltip`, `Modal`,
    /// menus, `ComboBox` popups) when wrapped around them: their content `Ui` is built from
    /// the `Context`'s style (spec §1.5). Popups and menus take [`ThemeAtlas::role_modifier`](crate::ThemeAtlas::role_modifier)
    /// or [`role_modifier`];
    /// `Window` and `Modal` take [`NativeThemeUiExt::native_frame`] for their chrome and this
    /// scope, or [`NativeThemeUiExt::native_set_style`], as the first statement *inside* their
    /// closure for their body (spec §1.5, §3.3).
    fn native_scope<R>(
        &mut self,
        role: Role,
        variant: RoleVariant,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R>;

    /// Replace this `Ui`'s own style with `role`'s in `variant` for the remainder of the `Ui`
    /// (`Ui::set_style`, `egui/src/ui.rs:387`), carrying its `TextStyle::Name` keys and
    /// lowering a text size above the cap as [`NativeThemeUiExt::native_scope`] does; nothing
    /// changes when no atlas is installed.
    /// Records this `Ui` and the role's corner radius for the focus ring as `native_scope`
    /// does, a later call on the same `Ui` replacing the record (spec §6.18). On the root `Ui`
    /// that `Context::run_ui` hands over, the ring reads the root's own style at the end of
    /// the pass instead, so a `Ui::reset_style` there (spec §4.4) is seen. The record covers the
    /// whole `Ui` while the restyle applies from this call on, and on any other `Ui` a style
    /// the application later sets by other means (`Ui::set_style`, `Ui::reset_style`) is
    /// not seen by the ring — spec §6.18's stated residuals.
    ///
    /// The spelling for a role that must be live on a `Ui` the application does not create:
    /// the body of a `Window` or `Modal` (spec §1.5), and the parent of a `Panel`, whose separator
    /// line is painted from the parent's style (spec §4.4).
    fn native_set_style(&mut self, role: Role, variant: RoleVariant);

    /// Replace this `Ui`'s own style with `style` for the remainder of the `Ui`
    /// (`Ui::set_style`, `egui/src/ui.rs:387`), the focus ring following it: this `Ui` is
    /// recorded with `style`'s `widgets.active.corner_radius`, a later call on the same `Ui`
    /// replacing the record, as [`NativeThemeUiExt::native_set_style`] records a role's cell
    /// (spec §6.18), so a widget focused in it is ringed at `style`'s corners and not at those
    /// of a role scope round it. With no atlas installed it is `Ui::set_style` alone. The style
    /// is set as given, with no `TextStyle::Name` keys carried and no text size lowered: a
    /// caller's own style holds its own keys, and its sizes are the caller's to clamp.
    /// The record covers the whole `Ui`, widgets drawn before the call included, while the
    /// style applies from the call on; a style the application later sets on this `Ui` by other
    /// means (`Ui::set_style`, `Ui::reset_style`) is not seen by the ring; and on the root `Ui`
    /// that `Context::run_ui` hands over the record never matches, so the ring reads the root's
    /// own style at the end of the pass, as for `native_set_style` (spec §6.18's residuals).
    ///
    /// The spelling for a `Ui` inside a role scope that draws in a style of the caller's own,
    /// such as the body of the widgets crate's `Expander`, which draws in the style the
    /// expander is shown in.
    fn native_set_style_with_ring(&mut self, style: impl Into<std::sync::Arc<egui::Style>>);

    /// `surface`'s [`egui::Frame`] ([`ThemeAtlas::surface_frame`](crate::ThemeAtlas::surface_frame)). When nothing is installed
    /// it is the frame egui itself builds for that container from this `Ui`'s style, the
    /// same as passing no frame: `Frame::window` for [`Surface::Window`] and
    /// [`Surface::WindowTitleBar`] (`egui/src/containers/window.rs:630-631`),
    /// `Frame::popup` for [`Surface::Dialog`], [`Surface::Popover`] and [`Surface::Tooltip`]
    /// (`egui/src/containers/modal.rs:100`, `egui/src/containers/popup.rs:603`),
    /// `Frame::group` for [`Surface::Card`] and [`Surface::GroupBox`] (`egui/src/ui.rs:2147-2148`),
    /// `Frame::side_top_panel` for [`Surface::Panel`] (`egui/src/containers/panel.rs:950`)
    /// and `Frame::central_panel` for [`Surface::CentralPanel`] (`:1243`).
    #[must_use = "this returns the frame recipe; hand it to a container's `.frame(..)`"]
    fn native_frame(&self, surface: Surface) -> egui::Frame;

    /// Whether a `Panel` framed by [`native_frame`](Self::native_frame)`(surface)` shows egui's
    /// separator line, for its `.show_separator_line(..)`: `false` where that frame draws the
    /// bar's stated stroke itself (a toolbar's or a status bar's outline or sided lines), so the
    /// line is drawn once, the bar's scope keeping the base style's `noninteractive.bg_stroke`
    /// for a `Separator` or a group in the bar; `false` too for the toolbar where the theme
    /// states `toolbar.separator`'s fill and the bar draws no line of its own (kde-breeze's), the
    /// toolbar's scope then holding the separator's line; `true` otherwise, and when nothing is
    /// installed.
    #[must_use = "hand it to the panel's `.show_separator_line(..)`"]
    fn native_separator_line(&self, surface: Surface) -> bool;

    /// Bring the `Window` this `Ui` is the body of in as the theme's dialogs enter
    /// (`dialog.entrance` over `dialog.entrance_transition`): it fades in, and from
    /// `dialog.entrance_distance` below its place where the theme states a rise (`FadeRise`), or
    /// grows from `dialog.entrance_scale` of its size about its middle where it states that
    /// (`ScaleFade`), past its size where the curve overshoots; its opacity goes by
    /// `dialog.entrance_fade_transition` where the theme states that.
    /// Call it every pass, as the first statement in the window's closure; the install plugin
    /// moves and fades the window's shapes at the end of the pass, its input in place.
    ///
    /// A `ScaleFade` with no such scale is drawn as `Fade`. egui's own fade
    /// of the window stays where the theme states no entrance or no transition of the opacity, or
    /// one whose timing draws no curve, under less motion than full, and with no atlas installed. A
    /// window leaves as egui closes it, at once or by its own fade; a dialog that also leaves by
    /// the theme is the widgets crate's `Dialog`.
    fn native_entrance(&mut self);

    /// Show `add_contents` in `area` with the theme's scroll bars: the whole groove in
    /// `scrollbar.track`'s fill with the line it states beside the content, and the handle in
    /// `scrollbar.thumb`'s fill and line at the state it is in, `focused` whether the view in
    /// `area` has the focus, whose handle is another on KDE (`UNFOCUSED_VIEW` in a view without
    /// it, and in a window that is not active). The handle's colours fade as the theme states.
    /// The groove ends `scrollbar.track`'s margin inside the view's ends, the handle runs its
    /// padding inside the groove's and is drawn `scrollbar.thumb`'s margin shorter at each of its
    /// own. Its input is egui's, which runs it in the same range from the second pass on, by
    /// `ScrollArea::scroll_bar_rect`; an `area` that has a rectangle of its own there keeps that,
    /// where it has had it since it was first shown. A bar laid over the content takes a press on
    /// all of the width it is drawn in, and a handle with no way to go, in a very short view,
    /// leaves the offset where it is.
    ///
    /// The contents keep this `Ui`'s own style, and the focus ring round a widget in them its
    /// corners; they fade out at an edge and move on after a drag as this `Ui`'s
    /// `spacing.scroll.fade` and `spacing.scroll.kinetic` say. A press on a bar does not focus
    /// anything by itself: ask [`scroll_bar_focuses_view`](crate::scroll_bar_focuses_view) with
    /// the output's `id` for it, where the view takes the focus. With no atlas installed it is
    /// `area.show(self, add_contents)`.
    ///
    /// From right to left a vertical bar stays at the right, as egui's `ScrollArea` has no
    /// option for the side; the line beside the content is then drawn on the left of the bar.
    fn native_scroll<R>(
        &mut self,
        area: egui::ScrollArea,
        focused: bool,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::scroll_area::ScrollAreaOutput<R>;
}

impl NativeThemeUiExt for egui::Ui {
    fn native_scope<R>(
        &mut self,
        role: Role,
        variant: RoleVariant,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let Some(atlas) = ThemeAtlas::from_ctx(self.ctx()) else {
            return self.scope(add_contents);
        };
        let styles = atlas.styles(self.ctx());
        let cell = styles.cell_for(self.ctx(), role, variant);
        let style = capped(carry_name_keys(self.style(), &cell), atlas.text_size_cap());
        let rings = styles.part_rings(role, variant);
        let look = ScopeLook::of(role, &style, &styles.base, rings);
        let style = match role {
            Role::Slider => number_on_pixels(self.ctx(), style),
            _ => style,
        };
        self.scope_builder(egui::UiBuilder::new().style(style), |child| {
            // A child `Ui` of this pass: no earlier record holds its id.
            record_scope(child.ctx(), child.unique_id(), look, false);
            register_popup(child, role);
            let r = atlas.resolved(child.ctx());
            let field = r.filter(|_| role == Role::Input);
            // a field of one line and a text area, each as the theme states it
            let keys = field.map(|r| {
                [
                    FieldKeys::of_line(r.input.interaction),
                    FieldKeys::of_area(r.text_area.interaction),
                ]
            });
            let caret = field.and_then(|r| TypedCaret::begin(child, r));
            let slider = r
                .filter(|_| role == Role::Slider)
                .map(|r| (r, OwnSliders::begin(child)));
            let progress = (role == Role::ProgressBar).then(|| OwnProgress::begin(child));
            let first = crate::plugin::widgets_laid(child);
            let inner = add_contents(child);
            if let Some(keys) = keys {
                crate::plugin::mark_focused_field(child, first, keys);
            }
            if let Some(caret) = caret
                && let Some((id, area)) = crate::plugin::focused_field(child, first)
            {
                caret.finish(child, id, area);
            }
            if let Some((r, sliders)) = slider {
                let disabled = matches!(
                    variant,
                    RoleVariant::Disabled | RoleVariant::SelectedDisabled
                );
                sliders.finish(child, first, r, &styles.base, disabled);
            }
            if let Some(progress) = progress {
                progress.finish(child, first);
            }
            inner
        })
    }

    fn native_set_style(&mut self, role: Role, variant: RoleVariant) {
        let Some(atlas) = ThemeAtlas::from_ctx(self.ctx()) else {
            return;
        };
        let styles = atlas.styles(self.ctx());
        let cell = styles.cell_for(self.ctx(), role, variant);
        let style = capped(carry_name_keys(self.style(), &cell), atlas.text_size_cap());
        let rings = styles.part_rings(role, variant);
        let look = ScopeLook::of(role, &style, &styles.base, rings);
        record_scope(self.ctx(), self.unique_id(), look, true);
        register_popup(self, role);
        self.set_style(match role {
            Role::Slider => number_on_pixels(self.ctx(), style),
            _ => style,
        });
    }

    fn native_set_style_with_ring(&mut self, style: impl Into<std::sync::Arc<egui::Style>>) {
        let style = style.into();
        if ThemeAtlas::from_ctx(self.ctx()).is_some() {
            record_scope(self.ctx(), self.unique_id(), ScopeLook::own(&style), true);
        }
        self.set_style(style);
    }

    fn native_frame(&self, surface: Surface) -> egui::Frame {
        match ThemeAtlas::from_ctx(self.ctx()) {
            Some(atlas) => atlas.styles(self.ctx()).frame(surface),
            None => egui_preset(surface, self.style()),
        }
    }

    fn native_separator_line(&self, surface: Surface) -> bool {
        ThemeAtlas::from_ctx(self.ctx())
            .is_none_or(|atlas| atlas.styles(self.ctx()).separator_line(surface))
    }

    fn native_entrance(&mut self) {
        register_entrance(self.ctx(), self.layer_id());
    }

    fn native_scroll<R>(
        &mut self,
        area: egui::ScrollArea,
        focused: bool,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::scroll_area::ScrollAreaOutput<R> {
        let Some(atlas) = ThemeAtlas::from_ctx(self.ctx()) else {
            return area.show(self, add_contents);
        };
        let caller = Arc::clone(self.style());
        let styles = atlas.styles(self.ctx());
        let mut style = capped(
            carry_name_keys(&caller, styles.cell(Role::Scrollbar, RoleVariant::Normal)),
            atlas.text_size_cap(),
        );
        // how the content moves and fades is this `Ui`'s, the bar alone the theme's
        let own = caller.spacing.scroll;
        let scroll = &mut Arc::make_mut(&mut style).spacing.scroll;
        scroll.fade = own.fade;
        scroll.kinetic = own.kinetic;
        if style.spacing.scroll.floating {
            // one colour for every state, so the opacity egui paints a floating handle at is
            // its alpha's share of that colour's (`scroll::shown_at`)
            let widgets = &mut Arc::make_mut(&mut style).visuals.widgets;
            widgets.hovered.bg_fill = widgets.inactive.bg_fill;
            widgets.active.bg_fill = widgets.inactive.bg_fill;
        }
        // not `native_scope`: its record would give the contents' focus ring the bar's corners
        self.scope_builder(egui::UiBuilder::new().style(style), |ui| {
            crate::scroll::along::show(ui, area, focused, |ui| {
                ui.set_style(caller);
                add_contents(ui)
            })
        })
        .inner
    }
}

/// `role`'s style in `variant` as an `egui::style::StyleModifier`, from the atlas installed in
/// `ui`'s `Context` ([`ThemeAtlas::from_ctx`](crate::ThemeAtlas::from_ctx)), in the scheme
/// `ui.ctx().theme()` reports and for the window whose pass runs, active or not:
/// [`ThemeAtlas::role_modifier`](crate::ThemeAtlas::role_modifier), which means the active
/// window, for a call site that holds a `Ui`. Feed it to the four acceptors that
/// method names: `Popup::style`, `MenuConfig::style`, `MenuBar::style` and
/// `ComboBox::popup_style`.
///
/// `None` when no atlas is installed: pass the acceptor nothing, and it keeps egui's own
/// style. There is no modifier that does that — `MenuConfig::style` and `MenuBar::style`
/// default to egui's `menu_style` (`egui/src/containers/menu.rs:83`, `:226`), which
/// `StyleModifier::default()`, a modifier whose `apply` does nothing
/// (`egui/src/style.rs:192-194`, `:224-228`), would replace — so this is a free function, not
/// a [`NativeThemeUiExt`] method, none of which returns an `Option`.
#[must_use]
pub fn role_modifier(
    ui: &egui::Ui,
    role: Role,
    variant: RoleVariant,
) -> Option<egui::style::StyleModifier> {
    let (theme, active) = (ui.ctx().theme(), window_active(ui.ctx()));
    ThemeAtlas::from_ctx(ui.ctx()).map(|atlas| atlas.role_modifier_in(theme, active, role, variant))
}

/// A menu bar's style as an `egui::style::StyleModifier`, from the atlas installed in `ui`'s
/// `Context` ([`ThemeAtlas::from_ctx`](crate::ThemeAtlas::from_ctx)), in the scheme
/// `ui.ctx().theme()` reports and for the window whose pass runs, active or not:
/// [`ThemeAtlas::menu_bar_modifier`](crate::ThemeAtlas::menu_bar_modifier), which means the
/// active window, for a call site that holds a `Ui`. Feed it to `MenuBar::style`; the menus the bar opens take
/// [`role_modifier`] with `Role::Menu` through `MenuConfig::style`.
///
/// `None` when no atlas is installed: pass `MenuBar::style` nothing, and it keeps egui's own
/// `menu_style` (`egui-0.37.0/src/containers/menu.rs:330`), for the reason [`role_modifier`]
/// gives.
#[must_use]
pub fn menu_bar_modifier(ui: &egui::Ui) -> Option<egui::style::StyleModifier> {
    let (theme, active) = (ui.ctx().theme(), window_active(ui.ctx()));
    ThemeAtlas::from_ctx(ui.ctx()).map(|atlas| atlas.menu_bar_modifier_in(theme, active))
}
