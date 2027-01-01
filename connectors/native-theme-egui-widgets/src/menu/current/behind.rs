//! What has the focus back as a window's menu closes, under the models of GTK, AppKit and WinUI
//! ([`super::Model`]): what had it as the menu opened (GN-27, windows.md E126), however the menu
//! closes, by a row the pointer or a key runs, a press outside or Escape. In one place, the end of
//! the pass ([`end`]), as egui takes the focus at a click and at Escape, and with the row that
//! held it, in different passes. Under every model a list, a table or a side bar a popup opened
//! over has it back so ([`view_behind`]).

use native_theme_egui::egui::{self, FocusDirection, Id, Key};

use super::{Drawn, Model, OpenMenus};
use crate::{keyboard, popups};

/// What had the focus of a window before its menu.
#[derive(Clone, Copy, Debug, Default)]
struct Behind {
    /// What had it while no popup was open, and before the press that may open one: at its click
    /// egui takes the focus from it, before the menu shows.
    last: Option<Id>,
    /// The widget of the last click, where that was the secondary button's or a long touch: the
    /// popup of its id is then egui's context menu of it, and not one it opened as a button.
    context: Option<Id>,
    menu: Option<Open>,
}

/// The menu of a window that shows, or has just closed.
#[derive(Clone, Copy, Debug)]
struct Open {
    /// `None` where the view behind noted it, which does not know the popup ([`view_behind`]).
    menu: Option<Id>,
    /// What gets the focus back.
    before: Option<Id>,
    /// Whether a key gave the focus to the view that noted it.
    by_key: bool,
    /// The widget a row's action gave the focus, which then gets it in place of that one
    /// ([`asked`]).
    asked: Option<Id>,
    /// What has the focus as the pass starts.
    start: Option<Id>,
    /// Whether egui's memory holds the menu open, and not the application.
    held: bool,
}

impl Behind {
    fn key(ctx: &egui::Context) -> Id {
        Id::unique((
            "native_theme_egui_widgets::menu::focus behind",
            ctx.viewport_id(),
        ))
    }

    fn of(ctx: &egui::Context) -> Self {
        let key = Self::key(ctx);
        ctx.data(|d| d.get_temp::<Self>(key)).unwrap_or_default()
    }

    fn keep(self, ctx: &egui::Context) {
        let key = Self::key(ctx);
        ctx.data_mut(|d| {
            d.insert_temp(key, self);
        });
    }

    /// Keeps that `menu` shows, and that `before` gets the focus back from it, a view which a key
    /// gave it where `by_key`.
    fn opens(
        mut self,
        ctx: &egui::Context,
        menu: Option<Id>,
        (before, by_key): (Option<Id>, bool),
    ) {
        self.menu = Some(Open {
            menu,
            before,
            by_key,
            asked: None,
            start: ctx.memory(|m| m.focused()),
            held: menu.is_none_or(|menu| egui::Popup::is_id_open(ctx, menu)),
        });
        self.keep(ctx);
    }

    /// Whether `menu` is the one that shows.
    fn is(&self, menu: Id) -> bool {
        self.menu.is_some_and(|open| open.menu == Some(menu))
    }

    /// The view that has noted a popup open over it ([`view_behind`]).
    fn view(&self) -> Option<Id> {
        self.menu.filter(|open| open.menu.is_none())?.before
    }
}

/// Says that a popup is open in this pass over a list, a table or a side bar whose widget `holder`
/// has the focus, or a `QMenu` of this crate's rows over any widget `holder` that has it
/// ([`super::own_keyboard`]). Until the popup is closed a menu of Qt's model has the keys as if nothing had the
/// focus ([`super::menu_keys`], and [`super::buttons`] for one of egui's own buttons), and egui's own
/// move of the focus by a key takes it to nothing
/// behind the menu ([`end`]); then the view has the focus again, as KDE's view keeps it all along
/// (kde-more.md K1300), which is drawn with it meanwhile ([`kept_focus`]). Under the other models the
/// menu says itself what has it back ([`shows`]).
pub(crate) fn view_behind(ctx: &egui::Context, holder: Id) {
    watch(ctx);
    // asked for by the plugin above, in whose hook none is registered
    keyboard::register(ctx);
    let behind = Behind::of(ctx);
    if behind.menu.is_none_or(|open| open.menu.is_none()) && behind.view() != Some(holder) {
        let by_key = native_theme_egui::focus_by_key(ctx, holder);
        behind.opens(ctx, None, (Some(holder), by_key));
    }
    // egui moves the focus by a Tab as the widget that has it is laid, and by an arrow at the end
    // of the pass
    if Drawn::of(ctx).shown(ctx) && ctx.input(|i| i.key_pressed(Key::Tab)) {
        ctx.memory_mut(|m| m.move_focus(FocusDirection::None));
    }
}

/// The view that has noted a popup open over it ([`view_behind`]).
pub(super) fn view(ctx: &egui::Context) -> Option<Id> {
    Behind::of(ctx).view()
}

/// Whether `id` is that view.
pub(crate) fn is_view(ctx: &egui::Context, id: Id) -> bool {
    view(ctx) == Some(id)
}

/// The view under an open `QMenu` ([`view_behind`]) while egui's focus is in the menu, or on nothing
/// until the view has it back, and whether a key gave it the focus. KDE's view has the focus all
/// along (kde-more.md K1300), so it is drawn with it.
pub(crate) fn kept_focus(ctx: &egui::Context) -> Option<(Id, bool)> {
    let behind = Behind::of(ctx);
    let view = behind.view()?;
    let by_key = behind.menu.is_some_and(|open| open.by_key);
    let focused = ctx.memory(|m| m.focused());
    let in_menu = focused.is_none_or(|id| popups::inside(ctx, id));
    (in_menu && crate::menu::q_menu_in(ctx)).then_some((view, by_key))
}

/// Has the focus of the window of `ctx` followed from the next pass on, for the menu that may
/// open in it.
pub(in crate::menu) fn watch(ctx: &egui::Context) {
    let _ = ctx.plugin_or_default::<OpenMenus>();
}

/// At the start of a pass: what has the focus while no popup is open. Not while a button is down
/// or in the pass it is released in, but in the one it is pressed in, whose widgets are still to
/// take the focus away. And whose context menu a click of this pass asks for.
pub(super) fn begin(ctx: &egui::Context) {
    let mut behind = Behind::of(ctx);
    let clicked = ctx.viewport(|viewport| {
        let (pointer, widgets) = (&viewport.input.pointer, &viewport.interact_widgets);
        let secondary = widgets.clicked.filter(|_| pointer.secondary_clicked());
        let context = widgets.long_touched.or(secondary);
        (context.is_some() || pointer.any_click()).then_some(context)
    });
    if let Some(context) = clicked {
        behind.context = context;
        behind.keep(ctx);
    }
    if let Some(open) = &mut behind.menu {
        open.start = ctx.memory(|m| m.focused());
        let open = *open;
        behind.keep(ctx);
        closes_at_press(ctx, open);
        return;
    }
    if popups::any_open(ctx) {
        return;
    }
    let before_a_click = ctx.input(|i| {
        let pointer = &i.pointer;
        pointer.any_pressed() || !(pointer.any_down() || pointer.any_released())
    });
    if before_a_click {
        behind.last = ctx.memory(|m| m.focused());
        behind.keep(ctx);
    }
}

/// Says that `menu`, no submenu, shows in this pass, and as it opens keeps what gets the focus
/// back: the widget that has it, a row of a menu and a title of a bar apart; else the one that had
/// it before the press that opened the menu, or the menu this one opens in place of; else what
/// `from` gives, which opened the menu.
pub(in crate::menu) fn shows(
    ctx: &egui::Context,
    menu: Id,
    from: impl FnOnce(&egui::Context) -> Option<Id>,
) {
    let behind = Behind::of(ctx);
    if behind.is(menu) {
        return;
    }
    let drawn = Drawn::of(ctx);
    let own = |id: &Id| drawn.row(*id).is_none() && !drawn.title(*id);
    let focused = ctx.memory(|m| m.focused());
    let before = focused
        .filter(own)
        .or(behind.last.filter(own))
        .or_else(|| from(ctx))
        .or(behind.last);
    behind.opens(ctx, Some(menu), (before, false));
}

/// [`shows`] for the menu of the title `title` of GTK's bar: the title gets the focus, whatever
/// had it before (GN-89.24).
pub(in crate::menu) fn shows_of_title(ctx: &egui::Context, menu: Id, title: Id) {
    let behind = Behind::of(ctx);
    if !behind.is(menu) {
        behind.opens(ctx, Some(menu), (Some(title), false));
    }
}

/// Asked as the contents of `menu` have been laid on `layer`: keeps the widget behind it that has
/// got the focus since the pass began, by the action of a row. Where a click ran the row, egui
/// takes the focus from a widget laid after the menu again in this pass, as the click is beside it.
pub(in crate::menu) fn asked(ctx: &egui::Context, menu: Id, layer: egui::LayerId) {
    let mut behind = Behind::of(ctx);
    let noted = |open: &&mut Open| open.menu.is_none_or(|own| own == menu);
    let Some(open) = behind.menu.as_mut().filter(noted) else {
        return;
    };
    let focused = ctx.memory(|m| m.focused());
    let Some(id) = focused.filter(|id| open.start != Some(*id)) else {
        return;
    };
    let drawn = Drawn::of(ctx);
    // not asked by its response, at whose reading egui takes the focus from a widget beside a click
    let inside = ctx.viewport(|viewport| {
        let laid = viewport.this_pass.widgets.get(id);
        laid.is_some_and(|widget| widget.layer_id == layer)
    });
    if !inside && drawn.row(id).is_none() && !drawn.title(id) {
        open.asked = Some(id);
        behind.keep(ctx);
    }
}

/// GTK's menu of a button closes at a press on that button, and the click the press becomes opens
/// it no more (GN-89.20); asked at the start of a pass, before the application lays the button. A
/// bar's title sees to its own.
fn closes_at_press(ctx: &egui::Context, open: Open) {
    let turns = ctx.input(|i| i.pointer.any_pressed() || i.pointer.any_released());
    if !turns || !open.held || Model::in_ctx(ctx) != Some(Model::Gtk) {
        return;
    }
    let Some(menu) = open.menu else {
        return;
    };
    let button = opener(ctx, menu)
        .filter(|id| !Drawn::of(ctx).title(*id))
        .and_then(|id| ctx.read_response(id));
    if let Some(button) = button {
        let _ = popups::close_at_press(ctx, menu, &button);
    }
}

/// The focus goes from title to title with the keys (WinUI's, windows.md E116): the next menu of
/// the bar gives it back to its own title.
pub(super) fn to_titles(ctx: &egui::Context) {
    let mut behind = Behind::of(ctx);
    behind.last = None;
    behind.keep(ctx);
}

/// The button `menu` is the popup of (`egui::Popup::default_response_id` of its response), as this
/// pass or the one before laid it; `None` for the widget whose context menu it is
/// (`egui::Response::context_menu`), which has the same id.
pub(super) fn opener(ctx: &egui::Context, menu: Id) -> Option<Id> {
    let context = Behind::of(ctx).context;
    ctx.viewport(|viewport| {
        [&viewport.this_pass, &viewport.prev_pass]
            .into_iter()
            .flat_map(|pass| pass.widgets.layers())
            .flat_map(|(_, widgets)| widgets)
            .find(|widget| {
                widget.enabled && widget.sense.senses_click() && widget.id.with("popup") == menu
            })
            .map(|widget| widget.id)
    })
    .filter(|id| context != Some(*id))
}

/// At the end of a pass: gives the focus back where the window's menu has closed and the focus is
/// on nothing or in it, and not on a widget a row or a press gave it, to the one a row
/// gave it where egui has taken it from there ([`asked`]); once no button is
/// down or released, at whose click egui takes it again. An arrow moves it from no view behind a
/// popup ([`view_behind`]), egui's move by one coming after this.
pub(super) fn end(ctx: &egui::Context) {
    let mut behind = Behind::of(ctx);
    let Some(open) = behind.menu else {
        return;
    };
    if behind
        .view()
        .is_some_and(|view| ctx.memory(|m| m.has_focus(view)))
    {
        ctx.memory_mut(|m| m.move_focus(FocusDirection::None));
    }
    let drawn = Drawn::of(ctx);
    let shows = || {
        drawn.pass == ctx.cumulative_pass_nr()
            && (drawn.rows.iter()).any(|row| Some(row.menu) == open.menu)
    };
    if popups::any_open(ctx) || !open.held && shows() {
        return;
    }
    let (down, released) = ctx.input(|i| (i.pointer.any_down(), i.pointer.any_released()));
    if down || released {
        if !down {
            ctx.request_repaint();
        }
        return;
    }
    // a button of egui's own is no row, and only a view notes a menu of them
    let view = behind.view().is_some();
    let in_it = |id| drawn.row(id).is_some() || view && popups::inside(ctx, id);
    behind.menu = None;
    behind.keep(ctx);
    let focused = ctx.memory(|m| m.focused());
    if let Some(before) = open.asked.or(open.before)
        && focused.is_none_or(in_it)
    {
        ctx.memory_mut(|m| m.request_focus(before));
        ctx.request_repaint();
    }
}
