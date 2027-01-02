//! Whose the keyboard is while a menu or a drop-down's list is open under a model of GTK, AppKit
//! or WinUI, and while a `QMenu` is: the popup's alone (GN-27 and GN-84.8 have the focus in it;
//! kde-more.md K1300). A key its model does not
//! read does nothing, and reaches neither the popup nor what lies behind it; an application's
//! shortcut, Ctrl or Cmd with a letter, goes on, but not past a `QMenu` ([`own_all`]). egui hands
//! every widget and the application one
//! input, so the keys are taken out of it before the pass, and kept for the popup
//! ([`dropped`]), which reads a letter of them, or an arrow while the focus is on what opened it.
//! Past a `QMenu` goes none at all: the keys its own rows read are in the input only while their
//! code runs ([`given`]), and the release of a key it took is taken too.

use std::collections::HashMap;

use native_theme_egui::egui::{
    self, Event, FocusDirection, Id, ImeEvent, Key, LayerId, Modifiers, ViewportId,
};

use crate::{menu, popups};

/// The popups of a viewport that have its keyboard, as a pass drew them.
#[derive(Debug)]
struct Owner {
    layers: Vec<LayerId>,
    /// The widget that keeps the focus for the popup's rows, as a drop-down does.
    holder: Option<Id>,
    /// Whether the holder is a field that is typed in, as an editable drop-down's.
    typed_in: bool,
    /// Whether they are `QMenu`s, which have an application's shortcuts too, and their `keys` with
    /// the focus behind them as well, out of the input ([`given`]).
    all: bool,
    /// The keys their model reads, without a modifier.
    keys: &'static [Key],
    focus: Focus,
}

/// What a pass has for the rows of a `QMenu` ([`given`]).
#[derive(Debug)]
struct Given {
    /// The keys they read, without a modifier.
    keys: &'static [Key],
    /// The presses of them that are out of the input.
    events: Vec<Event>,
    /// The menus.
    layers: Vec<LayerId>,
}

/// Where the focus was as the pass ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Focus {
    /// On a row of the popups, or on the widget that keeps it for them.
    Row,
    /// On a field in the popups that is typed in, whose the keys are then.
    Field,
    /// On the field that keeps it for them, which has its keys beside the popup's.
    Holder,
    /// On nothing, or on a widget behind them.
    Behind,
}

#[derive(Debug, Default)]
struct View {
    owner: Option<Owner>,
    /// The events taken out of the pass's input, each with how many left in it came before.
    dropped: Vec<(usize, Event)>,
    /// `None` where the pass's keys are no `QMenu`'s.
    given: Option<Given>,
    /// The keys held since a press that was taken out, which are not among egui's, each with whether
    /// a `QMenu` took it, which takes its release too.
    down: Vec<(Key, bool)>,
    /// The key that is still held after it closed a popup of the widget ([`use_up`]).
    held: Option<(Id, Key)>,
}

/// The plugin that takes the keys out of a viewport's input, registered by the first popup that
/// has them ([`own`]).
#[derive(Debug, Default)]
struct Keyboard {
    views: HashMap<ViewportId, View>,
}

impl egui::Plugin for Keyboard {
    fn debug_name(&self) -> &'static str {
        "native-theme-egui-widgets::keyboard"
    }

    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx();
        let Some(view) = self.views.get_mut(&ctx.viewport_id()) else {
            return;
        };
        // the release of a key that is used up is left to egui, which keeps the keys held by it
        if let Some((_, key)) = view.held
            && take_release(ctx, key)
        {
            view.held = None;
        }
        if let Some(given) = &view.given {
            move_by(ctx, given);
        }
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx();
        let Some(view) = self.views.get_mut(&ctx.viewport_id()) else {
            return;
        };
        let held = view.held;
        view.held = held.filter(|(id, _)| ctx.memory(|m| m.focused()) == Some(*id));
        if !popups::any_open(ctx) {
            view.owner = None;
        }
        let Some(owner) = &mut view.owner else {
            return;
        };
        // a submenu of a field alone lays no row, which would tell its layer
        let inside = |r: &egui::WidgetRect| {
            if owner.all {
                menu::in_chain(ctx, r.layer_id, &owner.layers)
            } else {
                owner.layers.contains(&r.layer_id) || popups::inside(ctx, r.id)
            }
        };
        owner.focus = match focused(ctx) {
            Some(r) if Some(r.id) == owner.holder && owner.typed_in => Focus::Holder,
            Some(r) if Some(r.id) == owner.holder => Focus::Row,
            Some(r) if !inside(&r) => Focus::Behind,
            Some(r) if r.sense.senses_drag() => Focus::Field,
            Some(_) => Focus::Row,
            None => Focus::Behind,
        };
    }

    fn input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        let Some(view) = self.views.get_mut(&input.viewport_id) else {
            return;
        };
        view.dropped.clear();
        view.given = None;
        if !input.focused {
            view.held = None;
            view.down.clear();
        }
        // egui marks a repeat after this, from the presses it is given alone
        let mut eguis = ctx.input_for(input.viewport_id, |i| i.keys_down.clone());
        let mut held = eguis.clone();
        held.extend(view.down.iter().map(|(key, _)| *key));
        for event in &mut input.events {
            let Event::Key {
                key,
                pressed,
                repeat,
                ..
            } = event
            else {
                continue;
            };
            if *pressed {
                *repeat = !held.insert(*key);
            } else {
                held.remove(key);
            }
        }
        if let Some((_, used_up)) = view.held {
            let mut held = true;
            input.events.retain(|event| match event {
                Event::Key { key, pressed, .. } if *key == used_up => {
                    held &= *pressed;
                    !held
                }
                _ => true,
            });
        }
        // a field in the popup has every key
        let owner = (view.owner.take()).filter(|owner| owner.focus != Focus::Field);
        let keys: &'static [Key] = match &owner {
            None => &[],
            Some(owner) if owner.focus == Focus::Behind && !owner.all => &[Key::Escape],
            Some(owner) => owner.keys,
        };
        let all = owner.as_ref().is_some_and(|owner| owner.all);
        let typed_in = (owner.as_ref()).is_some_and(|owner| owner.focus == Focus::Holder);
        let mut given = Vec::new();
        for event in std::mem::take(&mut input.events) {
            let rows = all && is_read(&event, keys);
            let goes = !rows && goes_on(&event, keys) && !(all && is_an_applications(&event));
            let goes = owner.is_none() || goes || typed_in && is_a_fields(&event);
            if let Event::Key { key, pressed, .. } = &event {
                let at = view.down.iter().position(|(down, _)| down == key);
                let taken = at.map(|at| view.down.swap_remove(at));
                if !*pressed {
                    if taken.is_some_and(|(_, by_menu)| by_menu) {
                        continue;
                    }
                    eguis.remove(key);
                } else if goes {
                    if taken.is_some() {
                        // a key still held from a press egui has not seen: it marks the repeat itself
                        ctx.input_mut_for(input.viewport_id, |i| i.keys_down.insert(*key));
                    }
                    eguis.insert(*key);
                } else if !eguis.contains(key) {
                    view.down.push(taken.unwrap_or((*key, all)));
                }
            }
            if goes {
                input.events.push(event);
            } else if rows {
                given.push(event);
            } else {
                view.dropped.push((input.events.len(), event));
            }
        }
        if let Some(owner) = owner.filter(|owner| owner.all) {
            view.given = Some(Given {
                keys,
                events: given,
                layers: owner.layers,
            });
        }
    }
}

/// At the start of a pass, what egui's focus does by the keys `given` taken out of its input
/// (`Focus::begin_pass`): an arrow moves it, and Escape takes it away, but not from the widget
/// behind the menu, which gets no key (kde-more.md K1300). And Return clicks the focused widget of a
/// menu that is no row of this crate's, whose code the keys are given to ([`given`]).
fn move_by(ctx: &egui::Context, given: &Given) {
    for event in &given.events {
        let Event::Key { key, .. } = event else {
            continue;
        };
        let to = match key {
            Key::ArrowDown => FocusDirection::Down,
            Key::ArrowUp => FocusDirection::Up,
            Key::ArrowLeft => FocusDirection::Left,
            Key::ArrowRight => FocusDirection::Right,
            Key::Enter | Key::Escape => {
                let Some(id) = ctx.memory(|m| m.focused()) else {
                    continue;
                };
                if *key == Key::Escape {
                    if !menu::is_view(ctx, id) {
                        ctx.memory_mut(|m| m.surrender_focus(id));
                    }
                } else if !menu::is_row(ctx, id)
                    && popups::layer_of(ctx, id)
                        .is_some_and(|layer| menu::in_chain(ctx, layer, &given.layers))
                {
                    ctx.input_mut(|i| i.events.push(click_on(id)));
                }
                continue;
            }
            _ => continue,
        };
        ctx.memory_mut(|m| m.move_focus(to));
    }
    if !given.events.is_empty() {
        // as egui asks for one after a pass with a key in its input
        ctx.request_repaint();
    }
}

/// The event that clicks `button`, whatever has the focus.
pub(crate) fn click_on(button: Id) -> Event {
    Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_tree: egui::accesskit::TreeId::ROOT,
        target_node: button.accesskit_id(),
        data: None,
    })
}

/// Whether `event` is left in the input while a popup that reads `keys` has the keyboard: a
/// release and a modifier pressed alone are, and an input method's event that types nothing.
pub(crate) fn goes_on(event: &Event, keys: &[Key]) -> bool {
    match event {
        Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } => is_modifier(*key) || is_read(event, keys) || is_shortcut(*key, *modifiers),
        // an empty one ends a composition in the field behind
        Event::Ime(ImeEvent::Preedit { text, .. } | ImeEvent::Commit(text)) => text.is_empty(),
        Event::Text(_) | Event::Ime(_) => false,
        _ => true,
    }
}

/// Whether `event` is a press of one of `keys` without a modifier.
fn is_read(event: &Event, keys: &[Key]) -> bool {
    matches!(
        event,
        Event::Key { key, pressed: true, modifiers, .. } if !modifiers.any() && keys.contains(key)
    )
}

/// Whether egui's text field reads `event`: the text typed, by whatever key, the keys that move
/// its caret and delete, with whatever modifiers, and those that leave it, with the modifiers egui
/// reads them with.
fn is_a_fields(event: &Event) -> bool {
    let Event::Key { key, modifiers, .. } = event else {
        return true;
    };
    match key {
        Key::ArrowLeft
        | Key::ArrowRight
        | Key::ArrowUp
        | Key::ArrowDown
        | Key::Home
        | Key::End
        | Key::Backspace
        | Key::Delete => true,
        Key::Enter => modifiers.matches_logically(Modifiers::NONE),
        Key::Tab => modifiers.is_none() || modifiers.shift_only(),
        Key::Escape => modifiers.is_none(),
        _ => false,
    }
}

/// Whether `event` is the press of an application's shortcut: Ctrl or Cmd with a letter, and the
/// three egui has events of their own for.
fn is_an_applications(event: &Event) -> bool {
    match event {
        Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } => is_shortcut(*key, *modifiers),
        Event::Copy | Event::Cut | Event::Paste(_) => true,
        _ => false,
    }
}

/// Ctrl or Cmd with a letter.
fn is_shortcut(key: Key, modifiers: Modifiers) -> bool {
    let mut name = key.name().chars();
    let letter = name.next().is_some_and(|c| c.is_ascii_alphabetic()) && name.next().is_none();
    letter && (modifiers.ctrl || modifiers.command || modifiers.mac_cmd)
}

/// Whether `key` is a function key, F1 to F35.
pub(crate) fn is_function(key: Key) -> bool {
    let number = key.name().strip_prefix('F').unwrap_or_default();
    number.starts_with(|c: char| c.is_ascii_digit())
}

/// egui's keys of the modifiers, and the locks, which egui-winit sends as presses too.
pub(crate) fn is_modifier(key: Key) -> bool {
    matches!(
        key,
        Key::ShiftLeft
            | Key::ShiftRight
            | Key::ControlLeft
            | Key::ControlRight
            | Key::AltLeft
            | Key::AltRight
            | Key::SuperLeft
            | Key::SuperRight
            | Key::CapsLock
            | Key::NumLock
    )
}

/// Gives the popup shown in this pass on `layer` the keyboard of the next one, its model reading
/// `keys`, with the widget that keeps the focus for its rows where one does. A menu and the
/// submenus opened from it have it together.
pub(crate) fn own(ctx: &egui::Context, layer: LayerId, holder: Option<Id>, keys: &'static [Key]) {
    own_with(ctx, layer, (holder, false, false), keys);
}

/// [`own`] for a `QMenu`, which has every key, an application's shortcut too, and which the view it
/// is open over keeps the focus under (kde-more.md K1300): `keys` are its rows' wherever the focus is
/// ([`given`]), and the others kept for it ([`dropped`]).
pub(crate) fn own_all(ctx: &egui::Context, layer: LayerId, keys: &'static [Key]) {
    own_with(ctx, layer, (None, false, true), keys);
}

/// Registers the plugin that takes the keys, for what calls [`own_all`] from inside a plugin of its
/// own.
pub(crate) fn register(ctx: &egui::Context) {
    let _ = ctx.plugin_or_default::<Keyboard>();
}

/// [`own`] for the list of the field `holder`, which keeps the focus and has the keys it is typed
/// in with beside `keys`.
pub(crate) fn own_beside(ctx: &egui::Context, layer: LayerId, holder: Id, keys: &'static [Key]) {
    own_with(ctx, layer, (Some(holder), true, false), keys);
}

fn own_with(
    ctx: &egui::Context,
    layer: LayerId,
    (holder, typed_in, all): (Option<Id>, bool, bool),
    keys: &'static [Key],
) {
    // rows laid in no popup have no keyboard of their own; the plugin's end of a pass, which clears
    // the owner then, is not run in the pass that registers it
    if !popups::any_open(ctx) {
        return;
    }
    let viewport = ctx.viewport_id();
    let keyboard = ctx.plugin_or_default::<Keyboard>();
    let mut keyboard = keyboard.lock();
    let view = keyboard.views.entry(viewport).or_default();
    let owner = view.owner.get_or_insert(Owner {
        layers: Vec::new(),
        holder,
        typed_in,
        all,
        keys,
        focus: Focus::Behind,
    });
    (owner.holder, owner.typed_in) = (holder, typed_in);
    (owner.all, owner.keys) = (all, keys);
    if !owner.layers.contains(&layer) {
        owner.layers.push(layer);
    }
}

/// Takes every further press of `key`, which closed a popup of the widget `id` in this pass, out of
/// the input until its release, which is taken too, or until the widget or the window loses the
/// focus.
pub(crate) fn use_up(ctx: &egui::Context, id: Id, key: Key) {
    // a press taken out before the pass is not among egui's held keys
    if !ctx.input(|i| i.key_down(key)) && take_release(ctx, key) {
        return;
    }
    let viewport = ctx.viewport_id();
    let keyboard = ctx.plugin_or_default::<Keyboard>();
    let mut keyboard = keyboard.lock();
    keyboard.views.entry(viewport).or_default().held = Some((id, key));
}

/// Takes the first release of `key` out of this pass's input; whether there was one.
fn take_release(ctx: &egui::Context, key: Key) -> bool {
    ctx.input_mut(|i| {
        let released =
            |event: &Event| matches!(event, Event::Key { key: k, pressed: false, .. } if *k == key);
        let at = i.events.iter().position(released);
        if let Some(at) = at {
            let _ = i.events.remove(at);
        }
        at.is_some()
    })
}

/// Lets `rows`, this crate's code of an open `QMenu`, read the keys the menu has in this pass out of
/// the input, where they are neither before nor after it: nothing else of the window hears them
/// (kde-more.md K1300). Where the keys are no `QMenu`'s ([`own_all`]) the input is left as it is.
pub(crate) fn given<R>(ctx: &egui::Context, rows: impl FnOnce() -> R) -> R {
    give(ctx);
    let laid = rows();
    take_back(ctx);
    laid
}

/// Lays `add`, an application's part of a menu, in the midst of [`given`] without those keys.
pub(crate) fn apart<R>(ctx: &egui::Context, add: impl FnOnce() -> R) -> R {
    take_back(ctx);
    let laid = add();
    give(ctx);
    laid
}

/// Puts the keys of [`given`] into this pass's input.
fn give(ctx: &egui::Context) {
    let given = of_this_view(ctx, |view| {
        let given = view.given.as_mut()?;
        Some(std::mem::take(&mut given.events))
    });
    if let Some(given) = given.filter(|given| !given.is_empty()) {
        ctx.input_mut(|i| i.events.extend(given));
    }
}

/// Takes the keys of [`given`] out of this pass's input, those no row has used up.
fn take_back(ctx: &egui::Context) {
    let Some(keys) = of_this_view(ctx, |view| view.given.as_ref().map(|given| given.keys)) else {
        return;
    };
    let left = ctx.input_mut(|i| {
        let (left, others) = std::mem::take(&mut i.events)
            .into_iter()
            .partition::<Vec<_>, _>(|event| is_read(event, keys));
        i.events = others;
        left
    });
    let _ = of_this_view(ctx, |view| {
        view.given.as_mut()?.events.extend(left);
        Some(())
    });
}

/// `f` of what the plugin keeps of the viewport of `ctx`, where it keeps something.
fn of_this_view<R>(ctx: &egui::Context, f: impl FnOnce(&mut View) -> Option<R>) -> Option<R> {
    let viewport = ctx.viewport_id();
    ctx.with_plugin(|keyboard: &mut Keyboard| keyboard.views.get_mut(&viewport).and_then(f))
        .flatten()
}

/// The keys and the text taken out of this pass's input, for the popup that has the keyboard;
/// given once.
pub(crate) fn dropped(ctx: &egui::Context) -> Vec<Event> {
    let dropped = placed(ctx).into_iter();
    dropped.map(|(_, event)| event).collect()
}

/// The widget with the focus ([`popups::laid`]). Not by `Context::read_response`, which takes the
/// focus from a widget at a click beside it in the pass, where that click has just given it the
/// focus too.
pub(crate) fn focused(ctx: &egui::Context) -> Option<egui::WidgetRect> {
    popups::laid(ctx, ctx.memory(|m| m.focused())?)
}

/// [`dropped`], and the events `take` answers `true` for, which are taken out of this pass's input
/// too, in the order they came.
pub(crate) fn heard(ctx: &egui::Context, take: impl Fn(&Event) -> bool) -> Vec<Event> {
    let mut events = Vec::new();
    in_order(ctx, |event, left| {
        let hears = !left || take(event);
        if hears {
            events.push(event.clone());
        }
        hears
    });
    events
}

/// The events of this pass in the order they came, each with whether it is left in the input,
/// where it stays; the others are given once, as [`dropped`] gives them.
pub(crate) fn events(ctx: &egui::Context) -> Vec<(Event, bool)> {
    let mut events = Vec::new();
    in_order(ctx, |event, left| {
        events.push((event.clone(), left));
        false
    });
    events
}

/// Gives `answer` the events of this pass in the order they came, those taken out of the input
/// ([`dropped`], given once) among those left in it (`true`), of which it takes the ones it answers
/// `true` for. It is called under the context's lock, which it must not ask for again.
pub(crate) fn in_order(ctx: &egui::Context, mut answer: impl FnMut(&Event, bool) -> bool) {
    let mut dropped = placed(ctx).into_iter().peekable();
    let mut place = 0_usize;
    ctx.input_mut(|i| {
        i.events.retain(|event| {
            while let Some((_, before)) = dropped.next_if(|(at, _)| *at <= place) {
                answer(&before, false);
            }
            place = place.saturating_add(1);
            !answer(event, true)
        });
    });
    for (_, event) in dropped {
        answer(&event, false);
    }
}

/// The events taken out of this pass's input, with their places; given once.
fn placed(ctx: &egui::Context) -> Vec<(usize, Event)> {
    of_this_view(ctx, |view| Some(std::mem::take(&mut view.dropped))).unwrap_or_default()
}

/// Whether `events` hold a press of `key` without a modifier.
pub(crate) fn presses(events: &[Event], key: Key) -> bool {
    events.iter().any(|event| {
        matches!(
            event,
            Event::Key { key: k, pressed: true, modifiers, .. } if *k == key && !modifiers.any()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A press of a key the popup reads goes to it, one with a modifier and any other key do
    /// not, nor what an input method types; a shortcut, a release, a modifier alone and the end of
    /// an input method's composition go on. Were its text no text, it would be typed into the field
    /// behind the popup.
    #[test]
    fn a_key_the_popup_does_not_read_is_taken() {
        let press = |key, pressed, modifiers| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        let preedit = |text: &str| {
            Event::Ime(ImeEvent::Preedit {
                text: text.to_owned(),
                active_range_chars: None,
            })
        };
        let none = Modifiers::NONE;
        for (event, goes) in [
            (preedit("に"), false),
            (preedit(""), true),
            (Event::Ime(ImeEvent::Commit("日".to_owned())), false),
            (Event::Ime(ImeEvent::Commit(String::new())), true),
            (press(Key::ArrowDown, true, none), true),
            (press(Key::ArrowDown, true, Modifiers::SHIFT), false),
            (press(Key::ArrowDown, true, Modifiers::CTRL), false),
            (press(Key::Home, true, none), false),
            (press(Key::Home, false, none), true),
            (press(Key::S, true, none), false),
            (press(Key::S, true, Modifiers::CTRL), true),
            (press(Key::S, true, Modifiers::ALT), false),
            (press(Key::AltLeft, true, Modifiers::ALT), true),
            (Event::Text("s".to_owned()), false),
            (Event::PointerGone, true),
        ] {
            assert_eq!(goes_on(&event, &[Key::ArrowDown]), goes, "{event:?}");
        }
    }

    /// A field whose list is open has what is typed, the keys of its caret with any modifier, and
    /// those that leave it as egui reads them. Were Enter, Tab and Escape its own with Ctrl too,
    /// the application would hear them past the open list.
    #[test]
    fn a_field_has_the_keys_it_reads() {
        let press = |key, modifiers| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
        for (event, its) in [
            (Event::Text("s".to_owned()), true),
            (Event::Paste("s".to_owned()), true),
            (press(Key::Home, ctrl), true),
            (press(Key::ArrowLeft, shift), true),
            (press(Key::Backspace, ctrl), true),
            (press(Key::Enter, none), true),
            (press(Key::Enter, ctrl), false),
            (press(Key::Tab, shift), true),
            (press(Key::Tab, ctrl), false),
            (press(Key::Escape, none), true),
            (press(Key::Escape, ctrl), false),
            (press(Key::S, none), false),
            (press(Key::F5, none), false),
            (press(Key::PageDown, none), false),
        ] {
            assert_eq!(is_a_fields(&event), its, "{event:?}");
        }
    }

    /// Ctrl with a letter and egui's own copy, cut and paste are an application's; a letter alone,
    /// Ctrl with an arrow and a release are not.
    #[test]
    fn a_shortcut_is_an_applications() {
        let press = |key, pressed, modifiers| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        };
        for (event, is) in [
            (press(Key::S, true, Modifiers::CTRL), true),
            (press(Key::S, true, Modifiers::NONE), false),
            (press(Key::S, false, Modifiers::CTRL), false),
            (press(Key::ArrowDown, true, Modifiers::CTRL), false),
            (Event::Copy, true),
            (Event::Cut, true),
            (Event::Paste("s".to_owned()), true),
            (Event::Text("s".to_owned()), false),
            (Event::PointerGone, false),
        ] {
            assert_eq!(is_an_applications(&event), is, "{event:?}");
        }
    }

    /// F4 and F12 are function keys, the letter F and the Home key are none.
    #[test]
    fn a_function_key_is_told_by_its_name() {
        for (key, is) in [
            (Key::F4, true),
            (Key::F12, true),
            (Key::F, false),
            (Key::Home, false),
        ] {
            assert_eq!(is_function(key), is, "{key:?}");
        }
    }
}
