//! The keys of a button-like widget (kde-more.md K177, K178): Space presses the focused widget
//! and its action runs when Space is released while the widget still has the focus; the focus
//! leaving while Space holds it cancels the press without the action, Escape among the ways,
//! since egui takes the focus away on it (egui-0.38.0 `src/memory/mod.rs`,
//! `Focus::begin_pass`); Enter and Return press nothing and pass on to the widgets around it
//! (a dialog's default button).
//! egui instead clicks a focused widget that senses clicks on the press of Space or Enter
//! (egui-0.38.0 `src/context.rs`, `Context::create_widget`), so the widget is added with those
//! presses out of the pass's input, and the click egui gives a press is handed it on Space's
//! release.

use native_theme_egui::egui;

/// What Space did to a widget in this pass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Press {
    /// Space holds the widget down: it is drawn pressed.
    pub(crate) held: bool,
    /// Space was released on the widget: its action runs, as a click.
    pub(crate) fired: bool,
}

/// Adds widget `id`, the next widget `add` adds to `ui`, with this pass's keys read as the
/// module says. While `id` is disabled or has no focus its keys are egui's and a press held
/// before is dropped. Space's presses are taken out of the input (the widget used them);
/// Enter's are put back after `add`, where they stood.
pub(crate) fn add<R>(
    ui: &mut egui::Ui,
    id: egui::Id,
    add: impl FnOnce(&mut egui::Ui, Press) -> R,
) -> R {
    let held_id = id.with("native_theme_space_held");
    let ctx = ui.ctx().clone();
    let was_held = ctx.data(|d| d.get_temp::<bool>(held_id)).unwrap_or(false);
    if !ui.is_enabled() || !ctx.memory(|m| m.has_focus(id)) {
        if was_held {
            ctx.data_mut(|d| d.remove::<bool>(held_id));
        }
        return add(ui, Press::default());
    }
    let (press, kept) = ctx.input_mut(|i| take(&mut i.events, was_held));
    ctx.data_mut(|d| {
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

/// Runs `add` with this pass's presses of Enter out of the input of `ctx`, put back after it
/// where they stood: the focused widget `add` adds, which egui would click on Enter
/// (`Context::create_widget`), is not clicked, and the widgets after it still see the key.
pub(crate) fn passing_enter<R>(ctx: &egui::Context, add: impl FnOnce() -> R) -> R {
    let kept = ctx.input_mut(|i| {
        let mut kept = Vec::new();
        let mut out = Vec::with_capacity(i.events.len());
        for event in std::mem::take(&mut i.events) {
            match event {
                egui::Event::Key {
                    key: egui::Key::Enter,
                    pressed: true,
                    ..
                } => kept.push((out.len(), event)),
                other => out.push(other),
            }
        }
        i.events = out;
        kept
    });
    let out = add();
    put_back(ctx, kept);
    out
}

/// Puts `kept`, events taken out of the input with the place each stood at among those left,
/// back at those places.
fn put_back(ctx: &egui::Context, kept: Vec<(usize, egui::Event)>) {
    ctx.input_mut(|i| {
        for (n, (at, event)) in kept.into_iter().enumerate() {
            let at = at.saturating_add(n).min(i.events.len());
            i.events.insert(at, event);
        }
    });
}

/// The look a box of a check box or radio button is drawn in this pass, written into each of
/// `widgets`' interactive entries, since egui draws a focused widget in its pressed entry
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

/// One pass's `events` for a focused widget that Space held (`held`) or not, in order: a press
/// of Space that is not a repeat holds it, its release while held fires it. Removes Space's
/// presses, repeats included; takes Enter's presses out with the place each stood at among
/// the events kept.
fn take(events: &mut Vec<egui::Event>, held: bool) -> (Press, Vec<(usize, egui::Event)>) {
    let mut press = Press { held, fired: false };
    let mut kept = Vec::new();
    let mut out = Vec::with_capacity(events.len());
    for event in std::mem::take(events) {
        match &event {
            egui::Event::Key {
                key: egui::Key::Space,
                pressed: true,
                repeat,
                ..
            } => {
                if !*repeat {
                    press.held = true;
                }
            }
            egui::Event::Key {
                key: egui::Key::Space,
                pressed: false,
                ..
            } if press.held => {
                press.held = false;
                press.fired = true;
                out.push(event);
            }
            egui::Event::Key {
                key: egui::Key::Enter,
                pressed: true,
                ..
            } => kept.push((out.len(), event)),
            _ => out.push(event),
        }
    }
    *events = out;
    (press, kept)
}
