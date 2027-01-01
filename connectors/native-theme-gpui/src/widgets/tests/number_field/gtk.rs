//! GNOME's spin button (`input.interaction` `GtkEntry`, gnome-rows.md
//! GN-89.27 to GN-89.30): where a step leaves the caret, the keys and the
//! buttons of the pointer that step, and when typed text is read.

use gpui::MouseButton;
use native_theme::{InputInteraction, MenuInteraction};

use super::super::overlay::later;
use super::*;

fn gnomes(r: &mut native_theme::ResolvedTheme) {
    r.input.interaction = Some(InputInteraction::GtkEntry);
}

fn pressed(cx: &mut VisualTestContext, key: &str) {
    activate_key(cx, key);
    cx.run_until_parked();
    redraw(cx);
}

/// `button` pressed on the arrow `selector`, `held` read before it is let
/// go, and the number after.
fn clicked(
    cx: &mut VisualTestContext,
    f: &Drawn,
    selector: &'static str,
    button: MouseButton,
) -> (f64, f64) {
    let at = centre(bounds(cx, selector));
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_mouse_down(at, button, Modifiers::none());
    cx.run_until_parked();
    redraw(cx);
    let held = f.value(cx);
    cx.simulate_mouse_up(at, button, Modifiers::none());
    cx.run_until_parked();
    redraw(cx);
    (held, f.value(cx))
}

/// GN-89.27: after a step by key, by an arrow and by the wheel nothing is
/// selected and the caret stands before the number; a part of a notch is no
/// step and leaves both. Qt's selects the number.
#[gpui::test]
fn gnomes_step_leaves_the_caret_before_the_number(base: &mut TestAppContext) {
    {
        let mut base = base.new_app();
        let (cx, f) = draw_edited(&mut base, fifty_from_ten, false, gnomes);
        for (key, want) in [("up", 51.0), ("down", 50.0), ("pageup", 60.0)] {
            f.caret(cx, 2);
            pressed(cx, key);
            assert_eq!((f.value(cx), f.selected(cx)), (want, 0..0), "{key}");
        }
        f.caret(cx, 1);
        f.wheel(cx, gpui::ScrollDelta::Lines(gpui::point(0., 1.)));
        assert_eq!((f.value(cx), f.selected(cx)), (60.0, 1..1), "a part");
        f.wheel(cx, NOTCH);
        assert_eq!((f.value(cx), f.selected(cx)), (61.0, 0..0), "a notch");
    }
    {
        let mut base = base.new_app();
        let (cx, f) = draw_edited(&mut base, fifty_from_ten, false, gnomes);
        let (held, _) = clicked(cx, &f, "native-step-up", MouseButton::Left);
        assert_eq!((held, f.selected(cx)), (51.0, 0..0), "an arrow");
        assert!(f.focused(cx));
    }
    let (cx, f) = draw(base, fifty_from_ten, false);
    f.caret(cx, 2);
    pressed(cx, "up");
    assert_eq!((f.value(cx), f.selected(cx)), (51.0, 0..2), "Qt's");
}

/// GN-89.28: Ctrl with the page keys goes to the range's ends; Alt, Shift and
/// Super with a step key make no step. Without the arm for Ctrl it would make
/// none either.
#[gpui::test]
fn gnomes_modifiers_step_by_none_but_to_the_ends(base: &mut TestAppContext) {
    for (key, want) in [
        ("secondary-pageup", 100.0),
        ("secondary-pagedown", 10.0),
        ("secondary-shift-pageup", 50.0),
        ("alt-up", 50.0),
        ("alt-pageup", 50.0),
        ("shift-down", 50.0),
        ("shift-pagedown", 50.0),
        ("super-up", 50.0),
        ("super-pagedown", 50.0),
    ] {
        // Command is the step modifier there.
        if cfg!(target_os = "macos") && key.starts_with("super") {
            continue;
        }
        let mut base = base.new_app();
        let (cx, f) = draw_edited(&mut base, fifty_from_ten, false, gnomes);
        f.caret(cx, 0);
        pressed(cx, key);
        assert_eq!(f.value(cx), want, "{key}");
    }
}

/// GN-89.28: on an arrow the middle button steps ten at its press, the
/// secondary goes to the range's end at its release, neither repeating; begun
/// beside the arrow the secondary does nothing. Qt's arrows take neither.
#[gpui::test]
fn gnomes_arrows_take_every_button(base: &mut TestAppContext) {
    let (middle, right) = (MouseButton::Middle, MouseButton::Right);
    for (selector, button, want) in [
        ("native-step-up", middle, (60.0, 60.0)),
        ("native-step-down", middle, (40.0, 40.0)),
        ("native-step-up", right, (50.0, 100.0)),
        ("native-step-down", right, (50.0, 10.0)),
    ] {
        let mut gnome = base.clone();
        let (cx, f) = draw_edited(&mut gnome, fifty_from_ten, false, gnomes);
        assert_eq!(clicked(cx, &f, selector, button), want, "{selector}");
        let mut qt = base.clone();
        let (cx, f) = draw(&mut qt, fifty_from_ten, false);
        assert_eq!(clicked(cx, &f, selector, button), (50.0, 50.0), "Qt's");
    }
    let (cx, f) = draw_edited(base, fifty_from_ten, false, gnomes);
    let (up, beside) = (
        centre(bounds(cx, "native-step-up")),
        point(px(390.), px(390.)),
    );
    cx.simulate_mouse_move(beside, None, Modifiers::none());
    cx.simulate_mouse_down(beside, right, Modifiers::none());
    cx.simulate_mouse_move(up, Some(right), Modifiers::none());
    cx.simulate_mouse_up(up, right, Modifiers::none());
    cx.run_until_parked();
    assert_eq!(f.value(cx), 50.0, "begun beside it");
}

/// GN-89.29: typed text is read at Enter, at a step, which steps from it, and
/// as the focus leaves; the caret stands before the number then. By Qt's
/// judging the number would change as it is typed and the letters be refused.
#[gpui::test]
fn gnomes_typed_text_is_read_when_it_is_taken(cx: &mut TestAppContext) {
    let (cx, f) = draw_edited(cx, fifty_from_ten, false, gnomes);
    f.retyped(cx, "42");
    assert_eq!(f.value(cx), 50.0, "typed, not taken");
    pressed(cx, "enter");
    assert_eq!((f.value(cx), f.selected(cx)), (42.0, 0..0), "Enter");
    f.retyped(cx, "27");
    pressed(cx, "up");
    assert_eq!((f.value(cx), f.selected(cx)), (28.0, 0..0), "a step");
    f.retyped(cx, "42x");
    assert_eq!(f.text(cx), "42x", "a letter is let in");
    pressed(cx, "enter");
    assert_eq!(
        (f.value(cx), f.text(cx), f.selected(cx)),
        (42.0, "42".into(), 0..0),
        "a letter after the number"
    );
    f.retyped(cx, "500");
    blurred(cx);
    assert_eq!(
        (f.value(cx), f.text(cx)),
        (100.0, "100".into()),
        "the focus leaves"
    );
    assert_eq!(*f.told.borrow(), [42.0, 27.0, 28.0, 42.0, 100.0].map(Some));
}

/// The focus taken away. gpui tells of a focus lost in an active window alone.
fn blurred(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    redraw(cx);
    cx.update(|window, cx| window.blur(cx));
    cx.run_until_parked();
    redraw(cx);
}

/// The reading as the focus leaves moves the caret only where it changed the
/// text, so a selection outlasts the menu that takes the focus, and Copy from
/// the bar's menu and from the field's own has it to copy. With the caret
/// always put before the number, neither would copy anything.
#[gpui::test]
fn gnomes_selection_outlasts_a_menu(cx: &mut TestAppContext) {
    let slot: Rc<RefCell<Option<Entity<NumberFieldState>>>> = Rc::default();
    let put = slot.clone();
    let cx = window_with_resolved(
        cx,
        Preset::KdeBreeze,
        ThemeContext::light(),
        |r| {
            gnomes(r);
            r.menu.interaction = Some(MenuInteraction::GtkPopoverMenu);
        },
        Box::new(move |window, cx| {
            let bar = window.use_keyed_state("edit-bar", cx, |_, cx| {
                MenuBar::of(Vec::new(), cx).menu("Edit", |b| {
                    b.item(MenuItem::new("Copy").action(Box::new(gpui_base::input::Copy)))
                })
            });
            let state = window.use_keyed_state("number-field-state", cx, fifty_from_ten);
            *put.borrow_mut() = Some(state.clone());
            div()
                .child(bar)
                .child(div().h(px(32.)).child(TextField::number_field(&state)))
                .into_any_element()
        }),
    );
    redraw(cx);
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    let f = Drawn {
        state: slot.borrow().clone().expect("the field was drawn"),
        told: Rc::default(),
        escapes: Rc::default(),
    };
    let input = f.input(cx);
    let select = |cx: &mut VisualTestContext| {
        f.caret(cx, 0);
        redraw(cx);
        cx.update(|_, cx| input.update(cx, |input, cx| input.set_selected_range(0..2, cx)));
        cx.write_to_clipboard(gpui::ClipboardItem::new_string("before".to_string()));
    };
    let copies = |cx: &mut VisualTestContext, row: &'static str| {
        later(cx, 1000);
        assert!(!f.focused(cx), "precondition: the menu has the focus");
        let at = centre(bounds(cx, row));
        cx.simulate_mouse_move(at, None, Modifiers::none());
        cx.simulate_click(at, Modifiers::none());
        later(cx, 1000);
        let copied = cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_deref(), Some("50"), "{row}");
        assert_eq!(f.selected(cx), 0..2, "{row}: still selected");
    };

    select(cx);
    let title = centre(bounds(cx, "native-menu-title-0"));
    cx.simulate_click(title, Modifiers::none());
    copies(cx, "native-menu-row-0-0");

    // The field's menu is the system's elsewhere.
    if cfg!(not(any(target_os = "macos", target_os = "windows"))) {
        select(cx);
        let text = bounds(cx, "native-number-value");
        let on = point(text.left() + px(4.), text.center().y);
        cx.simulate_mouse_down(on, MouseButton::Right, Modifiers::none());
        cx.simulate_mouse_up(on, MouseButton::Right, Modifiers::none());
        copies(cx, "native-menu-row-0-1");
    }

    // A text the reading changes leaves the caret before the number.
    f.retyped(cx, "42x");
    blurred(cx);
    assert_eq!((f.text(cx), f.selected(cx)), ("42".into(), 0..0));
}

/// The whole text taken away.
fn emptied(cx: &mut VisualTestContext, f: &Drawn) {
    let length = f.text(cx).len();
    let input = f.input(cx);
    cx.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.focus(window, cx);
            input.set_selected_range(0..length, cx);
        });
    });
    pressed(cx, "backspace");
    assert_eq!(f.text(cx), "", "precondition");
}

/// GN-89.30, its ranges and its texts: the number the text begins with
/// counts, 0 where it begins with none, then put into the range; a step goes
/// on from it. By the old value, or by the range's smallest, the emptied
/// field on -50 to 50 would not be 0.
#[gpui::test]
fn gnomes_text_is_the_number_it_begins_with(base: &mut TestAppContext) {
    let around: Make = |w, cx| NumberFieldState::new(42.0, -50.0..=50.0, w, cx);
    let above: Make = |w, cx| NumberFieldState::new(42.0, 10.0..=50.0, w, cx);
    let below: Make = |w, cx| NumberFieldState::new(-42.0, -50.0..=-10.0, w, cx);
    let from_0: Make = |w, cx| NumberFieldState::new(42.0, 0.0..=100.0, w, cx);
    let wide: Make = |w, cx| NumberFieldState::new(42.0, -50.0..=1000.0, w, cx);
    for (make, text, key, want) in [
        (around, "", "enter", 0.0),
        (above, "", "enter", 10.0),
        (below, "", "enter", -10.0),
        (from_0, "", "enter", 0.0),
        (around, "", "up", 1.0),
        (above, "", "up", 11.0),
        (below, "", "up", -10.0),
        (from_0, "", "up", 1.0),
        (around, "", "down", -1.0),
        (above, "", "down", 10.0),
        (below, "", "down", -11.0),
        (from_0, "", "down", 0.0),
        (around, "x", "enter", 0.0),
        (above, "x", "enter", 10.0),
        (wide, "427x", "enter", 427.0),
        (wide, "427x9", "enter", 427.0),
        (wide, "x7", "enter", 0.0),
        (wide, "-", "enter", 0.0),
        (wide, " 7", "enter", 7.0),
    ] {
        for leaves in [false, true] {
            // The focus leaving reads as Enter does.
            if leaves && key != "enter" {
                continue;
            }
            let mut base = base.new_app();
            let (cx, f) = draw_edited(&mut base, make, false, gnomes);
            emptied(cx, &f);
            f.typed(cx, text);
            if leaves {
                blurred(cx);
            } else {
                pressed(cx, key);
                assert_eq!(f.selected(cx), 0..0, "{text:?}, {key}: the caret");
            }
            assert_eq!(f.value(cx), want, "{text:?}, {key}, leaving: {leaves}");
            assert_eq!(f.text(cx), want.to_string(), "{text:?}, {key}");
        }
    }
}

/// GN-89.29: a focus by Tab selects all, a click in the text nothing.
#[gpui::test]
fn gnomes_tab_selects_the_number_and_a_click_does_not(base: &mut TestAppContext) {
    {
        let mut base = base.new_app();
        let (cx, f) = draw_edited(&mut base, fifty_from_ten, false, gnomes);
        cx.update(|window, _| window.activate_window());
        cx.simulate_keystrokes("tab");
        focus_next(cx);
        cx.run_until_parked();
        assert_eq!((f.focused(cx), f.selected(cx)), (true, 0..2), "Tab");
    }
    let (cx, f) = draw_edited(base, fifty_from_ten, false, gnomes);
    cx.update(|window, _| window.activate_window());
    let text = centre(bounds(cx, "native-number-value"));
    cx.simulate_click(text, Modifiers::none());
    cx.run_until_parked();
    redraw(cx);
    assert!(f.focused(cx));
    assert!(f.selected(cx).is_empty(), "a click");
}
