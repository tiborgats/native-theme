//! The keys of a button-like widget (kde-more.md K177, K178): Space presses the focused widget
//! and its action runs when Space is released while the widget still has the focus; the focus
//! leaving while Space holds it, the window losing the focus among the ways, cancels the press
//! without the action; Escape cancels it too and is used, and the widget keeps the focus, which
//! egui takes away on Escape (egui-0.38.0 `src/memory/mod.rs`, `Focus::begin_pass`), as Qt's
//! buttons answer them (kde-more.md K1059: Escape; K1060: the window deactivated); Enter and
//! Return press nothing and pass on to the widgets around it (a dialog's default button), except
//! on a push button in a
//! dialog, which they click on their press and at each of its auto-repeats (K177, K234: an
//! `autoDefault` push button; K966).
//! egui instead clicks a focused widget that senses clicks on the press of Space or Enter
//! (egui-0.38.0 `src/context.rs`, `Context::get_response`), so the widget is added with those
//! presses out of the pass's input, and the click egui gives a press is handed it on Space's
//! release.
//!
//! All of it only where the theme states `button.interaction` `QAbstractButton` (kde-breeze).
//! Where it states `GtkButton` (adwaita, gnome-rows.md GN-89.25, GN-89.26), Space and Enter click
//! the focused widget at their press, as egui does, a repeat of a held key clicks nothing, a
//! press of the pointer gives the focus ([`focus_at_press`]), and its release over the widget
//! clicks it wherever the pointer went between ([`click_let_go`]).
//! Where it states `WinUiButton` (windows-11, windows.md E144), Space holds the focused widget from
//! its press and clicks it at its release, Enter the same on a button and a segment
//! ([`Enter::Presses`]) and nothing on the others, another key between the two dropping the press;
//! a press of the pointer gives the focus and its release over the widget clicks it, as GTK's.
//! Where it states `NsButton` (macOS; F2F-2.1), whose keys were not measured, they are egui's, and
//! a press gives no focus, as egui gives none. Where it states none, and with no atlas, a widget's
//! keys are egui's own. Whether Tab reaches the widget is `button.takes_tab`'s ([`sense`],
//! [`passing_by`]).

use native_theme_egui::native_theme::{ButtonInteraction, ResolvedTheme};
use native_theme_egui::{ThemeAtlas, egui};

mod passed_by;

pub(crate) use passed_by::{no_stop, passed_by, passing_by, sense};

/// What Space, or an Enter that presses as Space does, did to a widget in this pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Press {
    /// The key holds the widget down: it is drawn pressed.
    pub(crate) held: bool,
    /// The key was released on the widget, or Enter pressed on one it clicks: its action runs, as
    /// a click.
    pub(crate) fired: bool,
}

/// What Enter does to the focused widget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Enter {
    /// Nothing, and it passes on.
    Passes,
    /// Under WinUI's buttons what Space does (a push and a toggle button, E144); under Qt's
    /// nothing, and it passes on.
    Presses,
    /// Under Qt's buttons its press clicks the widget and is used, an auto-repeat of it as the
    /// first press: in Qt's dialog each repeat of an Enter held into it goes to the focused
    /// control, which it presses (kde-more.md K966). Under WinUI's as [`Self::Presses`].
    Clicks,
}

/// Whose keys hold a button-like widget down from a key's press to its release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holds {
    Qt,
    WinUi,
}

impl Holds {
    /// The keys that hold a widget Enter does `enter` to.
    fn keys(self, enter: Enter) -> &'static [egui::Key] {
        if self == Self::WinUi && enter != Enter::Passes {
            &[egui::Key::Space, egui::Key::Enter]
        } else {
            &[egui::Key::Space]
        }
    }
}

/// The widget that let Enter pass on, in which pass of which viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Passed {
    viewport: egui::ViewportId,
    pass: u64,
    id: Option<egui::Id>,
}

impl Passed {
    /// The widget of `ctx` that has the focus.
    fn now(ctx: &egui::Context) -> Self {
        Self {
            viewport: ctx.viewport_id(),
            pass: ctx.cumulative_pass_nr(),
            id: ctx.memory(|m| m.focused()),
        }
    }

    fn key() -> egui::Id {
        egui::Id::unique("native-theme-enter-passed")
    }
}

/// Takes this pass's presses of Enter out of the input of `ctx`, where no widget has used them,
/// those with no modifier, an auto-repeat as the first press (K234: the dialog's default button
/// takes an Enter no widget took; K966, K1062: a repeat presses it too); whether there was one.
/// From a control that is no field, Shift+, Alt+ and Ctrl+Return press nothing in KDE's dialog
/// (K1062); egui has one key, `Key::Enter`, for Return and the keypad's Enter (egui-winit 0.38.0
/// `src/lib.rs`: `key_from_named_key`, `key_from_key_code`, the key's `location` unread), so the
/// keypad's Enter goes by Return's rule here, where
/// KDE's dialog presses the default button at Shift+ and Alt+keypad Enter. A focused
/// widget that senses clicks has used it (egui clicks it on Enter, and a field of many lines
/// takes it), unless it let it pass on ([`add`], [`passing_enter`]); a field of one line has
/// given the focus up by then. Ctrl+Enter (Command+Enter on a Mac) is taken too where a text
/// field of one line or of many has the focus or no widget has, which adds no line: KDE's
/// dialog accepts at it through its default button's shortcut (K585, K586); its repeat, which
/// no probe read, is taken as the plain key's is.
pub(crate) fn take_enter(ctx: &egui::Context) -> bool {
    // reading the focused widget's response at a click beside it takes its focus
    if !ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
        return false;
    }
    let now = Passed::now(ctx);
    let field = now
        .id
        .is_none_or(|id| egui::TextEdit::load_state(ctx, id).is_some());
    if field && take_enter_with(ctx, |m| m.matches_exact(egui::Modifiers::COMMAND)) {
        return true;
    }
    let used = now
        .id
        .and_then(|id| ctx.read_response(id))
        .is_some_and(|response| response.sense.senses_click())
        && !lets_enter_pass(ctx);
    if used {
        return false;
    }
    take_enter_with(ctx, |m| !m.any())
}

/// The text field of `ctx` that has the focus where this pass holds a press of Shift+Enter, the
/// one egui's field of one line gives the focus up at: egui's field reads its Return key by
/// `Modifiers::matches_logically`, which lets Shift pass (egui 0.38.0
/// `src/widgets/text_edit/builder.rs`), where KDE's line edit keeps the focus and sends
/// `returnPressed` (K586). Ask it before the field is laid ([`keep_field_at_shift_enter`]).
pub(crate) fn field_at_shift_enter(ctx: &egui::Context) -> Option<egui::Id> {
    let shift_enter = ctx.input(|i| {
        i.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Key {
                    key: egui::Key::Enter,
                    pressed: true,
                    modifiers,
                    ..
                } if modifiers.matches_exact(egui::Modifiers::SHIFT)
            )
        })
    });
    let focused = ctx.memory(|m| m.focused()).filter(|_| shift_enter)?;
    egui::TextEdit::load_state(ctx, focused).map(|_| focused)
}

/// Gives the focus back to `field` ([`field_at_shift_enter`]) where no widget holds it after the
/// field was laid: the field gave it up at Shift+Enter, which KDE's line edit does not (K586).
pub(crate) fn keep_field_at_shift_enter(ctx: &egui::Context, field: Option<egui::Id>) {
    if let Some(field) = field
        && ctx.memory(|m| m.focused()).is_none()
    {
        ctx.memory_mut(|m| m.request_focus(field));
    }
}

/// Takes this pass's presses of Enter, repeats too, whose modifiers `with` accepts out of the
/// input of `ctx`; whether there was one.
fn take_enter_with(ctx: &egui::Context, with: impl Fn(&egui::Modifiers) -> bool) -> bool {
    ctx.input_mut(|i| {
        let before = i.events.len();
        i.events.retain(|event| {
            !matches!(
                event,
                egui::Event::Key {
                    key: egui::Key::Enter,
                    pressed: true,
                    modifiers,
                    ..
                } if with(modifiers)
            )
        });
        i.events.len() < before
    })
}

/// Adds widget `id`, the next widget `add` adds to `ui`, with this pass's keys read as the
/// module says. While `id` is disabled or has no focus its keys are egui's and a press held
/// before is dropped. The presses of the keys that hold it are taken out of the input (the widget
/// used them); Enter's that `enter` does not use are put back after `add`, where they stood.
pub(crate) fn add<R>(
    ui: &mut egui::Ui,
    id: egui::Id,
    enter: Enter,
    add: impl FnOnce(&mut egui::Ui, Press) -> R,
) -> R {
    let held_id = id.with("native_theme_space_held");
    let ctx = ui.ctx().clone();
    let holds = match interaction(&ctx) {
        Some(ButtonInteraction::QAbstractButton) => Holds::Qt,
        Some(ButtonInteraction::WinUiButton) => Holds::WinUi,
        Some(ButtonInteraction::GtkButton) if ctx.memory(|m| m.has_focus(id)) => {
            ctx.data_mut(|d| d.remove::<bool>(held_id));
            // a repeat of the held key is no further press
            let kept = take_repeats(&ctx);
            let out = add(ui, Press::default());
            put_back(&ctx, kept);
            return out;
        }
        // egui's own keys where the theme states no `button.interaction`, or one whose keys were
        // not measured
        _ => {
            ctx.data_mut(|d| d.remove::<bool>(held_id));
            return add(ui, Press::default());
        }
    };
    let keys = holds.keys(enter);
    let mut was_held = ctx.data(|d| d.get_temp::<bool>(held_id)).unwrap_or(false);
    if was_held && ui.is_enabled() && escaped(&ctx) {
        // Escape cancels the press and the widget keeps the focus, which egui took away at the
        // pass's start, the key used (K1059; under WinUI's buttons it is another key)
        ctx.memory_mut(|m| m.request_focus(id));
        ctx.input_mut(|i| i.events.retain(|e| !is_escape(e)));
        ctx.data_mut(|d| d.remove::<bool>(held_id));
        return add(ui, Press::default());
    }
    if was_held && window_left(&ctx, keys) {
        // the window lost the focus, or the key's release went elsewhere: the press is cancelled
        // (K1060)
        ctx.data_mut(|d| d.remove::<bool>(held_id));
        was_held = false;
    }
    if !ui.is_enabled() || !ctx.memory(|m| m.has_focus(id)) {
        if was_held {
            ctx.data_mut(|d| d.remove::<bool>(held_id));
        }
        return add(ui, Press::default());
    }
    let passed = Passed::now(&ctx);
    let (press, kept) = ctx.input_mut(|i| take(&mut i.events, was_held, (holds, enter)));
    ctx.data_mut(|d| {
        d.insert_temp(Passed::key(), passed);
        if press.held {
            d.insert_temp(held_id, true);
        } else {
            d.remove::<bool>(held_id);
        }
    });
    let click = press.fired.then_some(egui::Event::Key {
        key: egui::Key::Space,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    });
    if let Some(click) = &click {
        ctx.input_mut(|i| i.events.push(click.clone()));
    }
    let out = add(ui, press);
    if let Some(click) = &click {
        ctx.input_mut(|i| {
            if let Some(at) = i.events.iter().position(|e| e == click) {
                i.events.remove(at);
            }
        });
    }
    put_back(&ctx, kept);
    out
}

/// Gives the widget of `response` the focus at a press of the primary button on it where the
/// theme states GTK's buttons, as all of them but the switch take it (GN-89.25), or WinUI's (E144),
/// whose ring does not show then, the theme stating it for a focus that followed a key; egui gives
/// a widget none at a press. Asked as the widget is laid.
pub(crate) fn focus_at_press(response: &egui::Response, r: &ResolvedTheme) {
    if !acts_at_release(r) || !response.enabled() {
        return;
    }
    let on_it =
        response.is_pointer_button_down_on() || response.clicked_by(egui::PointerButton::Primary);
    if on_it && response.ctx.input(|i| i.pointer.primary_pressed()) {
        response.request_focus();
    }
}

/// Whether `r` states the buttons of GTK or WinUI, which a press gives the focus and the release
/// over them clicks wherever the pointer went between.
fn acts_at_release(r: &ResolvedTheme) -> bool {
    matches!(
        r.button.interaction,
        Some(ButtonInteraction::GtkButton | ButtonInteraction::WinUiButton)
    )
}

/// What this pass's keypad keys make of the focused check box `id` of two states where the theme
/// states WinUI's buttons: `+` checks it and `-` unchecks it, at the press, used (E144). egui tells
/// the keypad's `+` by its place on the keyboard (egui-winit 0.38.1 `src/lib.rs`,
/// `key_from_key_code`: `NumpadAdd` alone is `Key::Plus`), and the keypad's `-` from the other one
/// not at all, so either unchecks. `None` where none was pressed.
pub(crate) fn sign(ctx: &egui::Context, id: egui::Id, r: &ResolvedTheme) -> Option<bool> {
    if r.button.interaction != Some(ButtonInteraction::WinUiButton)
        || !ctx.memory(|m| m.has_focus(id))
    {
        return None;
    }
    let mut sign = None;
    ctx.input_mut(|i| {
        i.events.retain(|event| {
            let egui::Event::Key {
                key,
                physical_key,
                pressed: true,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            let checks = match key {
                egui::Key::Plus if *physical_key == Some(egui::Key::Plus) => true,
                egui::Key::Minus => false,
                _ => return true,
            };
            if modifiers.any() {
                return true;
            }
            sign = Some(checks);
            false
        });
    });
    sign
}

/// The control a button of the pointer went down on, followed until it is let go ([`let_go`]).
#[derive(Clone, Copy, Debug)]
struct Down {
    id: egui::Id,
    /// The last pass that laid the control: one it was not laid in ends the press.
    pass: u64,
    /// Where across the window the press began.
    from: Option<f32>,
    /// Whether the pointer has gone further across since than egui's click does.
    sideways: bool,
}

/// Which buttons of the pointer act on a control.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Buttons {
    Primary,
    Any,
}

/// How the press of a control ended.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LetGo {
    sideways: bool,
}

/// Whether one of the `buttons` is let go in this pass, wherever that is, whose press began on the
/// enabled control of `response`, however long it was held and wherever the pointer went between;
/// egui's own click is short and in its place. None where the press moved something else, as a
/// window egui moves by its content, and none at a touch, whose drag scrolls. Asked once in each
/// pass that lays the control, under GTK's models (GN-89.9, GN-89.20, GN-89.25) and WinUI's
/// buttons (E144).
pub(crate) fn let_go(response: &egui::Response, buttons: Buttons) -> Option<LetGo> {
    let ctx = &response.ctx;
    let most = ctx.options(|o| o.input_options.max_click_dist);
    let (pressed, released, touched, x) = ctx.input(|i| {
        let pointer = &i.pointer;
        let (pressed, released) = match buttons {
            Buttons::Primary => (pointer.primary_pressed(), pointer.primary_released()),
            Buttons::Any => (pointer.any_pressed(), pointer.any_released()),
        };
        let x = pointer.latest_pos().map(|pos| pos.x);
        (pressed, released, i.any_touches(), x)
    });
    let now = ctx.cumulative_pass_nr();
    let key = egui::Id::unique(("native_theme_egui_widgets::keys::down", ctx.viewport_id()));
    let own = ctx
        .data(|d| d.get_temp::<Down>(key))
        .filter(|down| down.id == response.id);
    if pressed || released && own.is_some() {
        let on_it = pressed && !touched && response.enabled();
        if on_it && response.is_pointer_button_down_on() {
            let down = Down {
                id: response.id,
                pass: now,
                from: x,
                sideways: false,
            };
            ctx.data_mut(|d| d.insert_temp(key, down));
        } else if own.is_some() {
            ctx.data_mut(|d| d.remove::<Down>(key));
        }
    }
    let mut down = own.filter(|down| !pressed && down.pass.saturating_add(1) >= now)?;
    down.pass = now;
    down.sideways |= down
        .from
        .zip(x)
        .is_some_and(|(from, x)| (x - from).abs() > most);
    if !released {
        ctx.data_mut(|d| d.insert_temp(key, down));
        return None;
    }
    let moved = ctx.drag_stopped_id().filter(|id| *id != response.id);
    (moved.is_none() && response.enabled()).then_some(LetGo {
        sideways: down.sideways,
    })
}

/// Clicks the control of `response` where the theme states GTK's buttons or WinUI's and the
/// primary button is let go over it after a press on it that egui counts no click of ([`let_go`];
/// GN-89.25, E144); whether it did. A control that `slides` with the pointer, as a switch, is not
/// clicked by a press that went to its side.
pub(crate) fn click_let_go(response: &mut egui::Response, r: &ResolvedTheme, slides: bool) -> bool {
    if !acts_at_release(r) {
        return false;
    }
    let over = let_go(response, Buttons::Primary)
        .is_some_and(|ended| response.contains_pointer() && !(slides && ended.sideways));
    let clicks = over && !response.clicked();
    if clicks {
        response
            .flags
            .set(egui::response::Flags::FAKE_PRIMARY_CLICKED, true);
    }
    clicks
}

/// What the theme installed in `ctx` states of its buttons' keys (`button.interaction`); with none
/// stated, or no atlas, a button-like widget's keys are egui's own.
fn interaction(ctx: &egui::Context) -> Option<ButtonInteraction> {
    ThemeAtlas::from_ctx(ctx)?.resolved(ctx)?.button.interaction
}

/// A press of Escape with no modifier.
fn is_escape(event: &egui::Event) -> bool {
    matches!(
        event,
        egui::Event::Key {
            key: egui::Key::Escape,
            pressed: true,
            modifiers,
            ..
        } if !modifiers.any()
    )
}

/// Whether this pass's input of `ctx` holds an Escape that took the focus away: egui's
/// `Focus::begin_pass` lets go of the focus on it (egui-0.38.0 `src/memory/mod.rs`).
fn escaped(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.events.iter().any(is_escape)) && ctx.memory(|m| m.focused().is_none())
}

/// Whether the window lost the keyboard's focus in this pass, or none of `keys` is down any more
/// while this pass holds no release of one: the release went to another window.
fn window_left(ctx: &egui::Context, keys: &[egui::Key]) -> bool {
    ctx.input(|i| {
        let released = i.events.iter().any(|e| {
            matches!(
                e,
                egui::Event::Key {
                    key,
                    pressed: false,
                    ..
                } if keys.contains(key)
            )
        });
        !i.focused
            || i.events.contains(&egui::Event::WindowFocused(false))
            || (!released && !keys.iter().any(|key| i.keys_down.contains(key)))
    })
}

/// Runs `add` with this pass's presses of Enter out of the input of `ctx`, put back after it
/// where they stood: the focused widget `add` adds, which egui would click on Enter
/// (`Context::get_response`), is not clicked, and the widgets after it still see the key.
pub(crate) fn passing_enter<R>(ctx: &egui::Context, add: impl FnOnce() -> R) -> R {
    let kept = take_out(ctx, |event| {
        matches!(
            event,
            egui::Event::Key {
                key: egui::Key::Enter,
                pressed: true,
                ..
            }
        )
    });
    let_enter_pass(ctx);
    let out = add();
    put_back(ctx, kept);
    out
}

/// Says of the widget of `ctx` that has the focus that it lets this pass's Enter pass on.
pub(crate) fn let_enter_pass(ctx: &egui::Context) {
    let passed = Passed::now(ctx);
    ctx.data_mut(|d| d.insert_temp(Passed::key(), passed));
}

/// Whether the widget of `ctx` that has the focus lets this pass's Enter pass on.
pub(crate) fn lets_enter_pass(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<Passed>(Passed::key())) == Some(Passed::now(ctx))
}

/// [`take_out`] of the repeats of a held Space or Enter, at each of which egui clicks the focused
/// widget and GTK none (GN-89.26).
pub(crate) fn take_repeats(ctx: &egui::Context) -> Vec<(usize, egui::Event)> {
    take_out(ctx, |event| {
        matches!(
            event,
            egui::Event::Key {
                key: egui::Key::Space | egui::Key::Enter,
                pressed: true,
                repeat: true,
                ..
            }
        )
    })
}

/// Takes the events `of` accepts out of this pass's input of `ctx`, each with the place it stood
/// at among those left, for [`put_back`].
fn take_out(ctx: &egui::Context, of: impl Fn(&egui::Event) -> bool) -> Vec<(usize, egui::Event)> {
    ctx.input_mut(|i| {
        let mut kept = Vec::new();
        let mut out = Vec::with_capacity(i.events.len());
        for event in std::mem::take(&mut i.events) {
            if of(&event) {
                kept.push((out.len(), event));
            } else {
                out.push(event);
            }
        }
        i.events = out;
        kept
    })
}

/// Puts `kept`, events taken out of the input with the place each stood at among those left,
/// back at those places.
pub(crate) fn put_back(ctx: &egui::Context, kept: Vec<(usize, egui::Event)>) {
    ctx.input_mut(|i| {
        for (n, (at, event)) in kept.into_iter().enumerate() {
            let at = at.saturating_add(n).min(i.events.len());
            i.events.insert(at, event);
        }
    });
}

/// The look a box of a check box or radio button, or a segment, is drawn in this pass, written
/// into each of `widgets`' interactive entries, since egui draws a focused widget in its pressed entry
/// (egui-0.38.0 `src/style/widget_visuals.rs`, `Widgets::style`) and the platforms draw a
/// focus apart from a press: the pressed entry while a pointer button is down on it (`last`,
/// its response of the last pass) or Space holds it under the pointer; with Space holding it
/// and the pointer elsewhere, `alone`'s change of the pressed entry, the theme's `PRESSED`
/// without `HOVER` (Breeze draws the hover line under the pointer only, kde-more.md K178);
/// else the hovered entry under the pointer, else the resting one.
pub(crate) fn lay(
    widgets: &mut egui::style::Widgets,
    last: Option<&egui::Response>,
    press: Press,
    alone: impl FnOnce(egui::style::WidgetVisuals) -> egui::style::WidgetVisuals,
) {
    let hovered = last.is_some_and(egui::Response::hovered);
    let down = last.is_some_and(egui::Response::is_pointer_button_down_on);
    let drawn = if down || (press.held && hovered) {
        widgets.active
    } else if press.held {
        alone(widgets.active)
    } else if hovered {
        widgets.hovered
    } else {
        widgets.inactive
    };
    widgets.inactive = drawn;
    widgets.hovered = drawn;
    widgets.active = drawn;
}

/// One pass's `events` for a focused widget that a key held (`held`) or not, in order: a press
/// of a key that holds it ([`Holds::keys`]) and is no repeat holds it, its release while held
/// fires it. Removes those keys' presses, repeats included; takes Enter's other presses out with
/// the place each stood at among the events kept, but for one that clicks under Qt's buttons
/// (`enter`), which is gone and fires it. Under WinUI's another key's press lets it go without
/// firing (E144).
fn take(
    events: &mut Vec<egui::Event>,
    held: bool,
    (holds, enter): (Holds, Enter),
) -> (Press, Vec<(usize, egui::Event)>) {
    let keys = holds.keys(enter);
    let win_ui = holds == Holds::WinUi;
    let mut press = Press { held, fired: false };
    let mut kept = Vec::new();
    let mut out = Vec::with_capacity(events.len());
    for event in std::mem::take(events) {
        match &event {
            egui::Event::Key {
                key,
                pressed: true,
                repeat,
                ..
            } if keys.contains(key) => {
                if !*repeat {
                    press.held = true;
                }
            }
            egui::Event::Key {
                key,
                pressed: false,
                ..
            } if press.held && keys.contains(key) => {
                press.held = false;
                press.fired = true;
                out.push(event);
            }
            egui::Event::Key {
                key: egui::Key::Enter,
                pressed: true,
                ..
            } if enter == Enter::Clicks => press.fired = true,
            egui::Event::Key {
                key: egui::Key::Enter,
                pressed: true,
                ..
            } => {
                press.held &= !win_ui;
                kept.push((out.len(), event));
            }
            egui::Event::Key { pressed: true, .. } => {
                press.held &= !win_ui;
                out.push(event);
            }
            _ => out.push(event),
        }
    }
    *events = out;
    (press, kept)
}
