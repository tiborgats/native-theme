//! What GTK's menu and menu bar do with each key and press (`menu.interaction` `GtkPopoverMenu`,
//! GN-89.15 to GN-89.24).

use super::models::{event, focused, model};
use super::*;

use native_theme_egui::egui::{Modifiers, PointerButton, Pos2};
use native_theme_egui::native_theme::Direction;

/// A place in the window with no widget on it.
const OUT: Pos2 = egui::pos2(700.0, 500.0);

/// No row.
const NONE: [&str; 0] = [];

/// A bar under GTK's model, its titles drawn often enough for the keys to go between them.
fn gtk() -> Bar {
    let bar = Bar::new(&model("gtk_popover_menu"));
    let _ = bar.step(vec![]);
    let _ = bar.step(vec![]);
    bar
}

/// A press of `key` with `modifiers` and its release, each with the passes after it.
fn press(bar: &Bar, key: Key, modifiers: Modifiers) -> egui::FullOutput {
    for pressed in [true, false] {
        let _ = bar.step(vec![event(key, pressed, modifiers)]);
        for _ in 0..3 {
            let _ = bar.step(vec![]);
        }
    }
    bar.step(vec![])
}

/// `button` goes down at `at` or is let go there, and the pass after it.
fn button(bar: &Bar, at: Pos2, button: PointerButton, pressed: bool) {
    let _ = bar.step(vec![egui::Event::PointerButton {
        pos: at,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    }]);
    let _ = bar.step(vec![]);
}

fn title(bar: &Bar, n: usize) -> egui::Response {
    bar.titles.borrow()[n].clone()
}

/// Whether the title `n` has the focus.
fn on_title(bar: &Bar, n: usize) -> bool {
    bar.ctx.memory(|m| m.focused()) == Some(title(bar, n).id)
}

/// GN-89.15, GN-89.16: Ctrl+Down and Tab are Down, Ctrl+Up and Shift+Tab Up, round the ends and
/// over what cannot be chosen; Shift with an arrow, Home, End and the page keys leave the current
/// row. The row is lit and no submenu opens.
#[test]
fn each_key_moves_the_row_of_a_gtk_menu_as_measured() {
    let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
    let bar = gtk();
    bar.open(0);
    assert_eq!(focused(&bar), Some("Open"), "as it opens");
    for (key, modifiers, on) in [
        (Key::ArrowDown, ctrl, "Recent"),
        (Key::Tab, none, "Quit"),
        (Key::Tab, none, "Open"),
        (Key::Tab, shift, "Quit"),
        (Key::ArrowUp, ctrl, "Recent"),
        (Key::ArrowDown, shift, "Recent"),
        (Key::ArrowUp, shift, "Recent"),
        (Key::Home, none, "Recent"),
        (Key::End, none, "Recent"),
        (Key::PageDown, none, "Recent"),
        (Key::PageUp, none, "Recent"),
    ] {
        let out = press(&bar, key, modifiers);
        let case = format!("{key:?} with {modifiers:?}");
        assert_eq!(focused(&bar), Some(on), "{case}");
        assert_eq!(bar.lit(&out), [on], "{case}");
        assert_eq!(bar.shown(), FILE, "{case}");
    }

    let bar = gtk();
    bar.open(1);
    assert_eq!(focused(&bar), Some("Cut"), "past the disabled first");
    let _ = press(&bar, Key::Tab, shift);
    assert_eq!(focused(&bar), Some("Paste"), "past it, round the end");
}

/// GN-89.16, GN-89.17: Enter and Space run the row at the key's press, and open the submenu of a
/// row that has one, its first row current.
#[test]
fn enter_and_space_act_at_the_press_in_a_gtk_menu() {
    for key in [Key::Enter, Key::Space] {
        let bar = gtk();
        bar.open(0);
        let _ = bar.step(pressed(key).events);
        assert_eq!(*bar.ran.borrow(), ["Open"], "{key:?}, still down");
        let _ = bar.step(vec![event(key, false, Modifiers::NONE)]);
        assert_eq!(bar.shown(), NONE, "{key:?}");

        let bar = gtk();
        bar.open(0);
        let _ = press(&bar, Key::ArrowDown, Modifiers::NONE);
        let _ = press(&bar, key, Modifiers::NONE);
        assert!(bar.shown().contains(&"One"), "{key:?} opens the submenu");
        assert_eq!(focused(&bar), Some("One"), "{key:?}");
        assert_eq!(*bar.ran.borrow(), NONE, "{key:?}");
    }
}

/// GN-89.26: a repeat of a held Enter or Space is no further press: held on a row it runs that one
/// and the title, which has the focus then, opens its menu no more; held on a closed title it
/// opens the menu and runs none of its rows; and held on a submenu's row it opens that one. Were
/// the repeats left to egui, the first would open the menu again and run its first row.
#[test]
fn a_held_key_acts_once_in_gtks_menus() {
    for key in [Key::Enter, Key::Space] {
        let hold = |bar: &Bar| {
            for _ in 0..4 {
                let _ = bar.step(vec![event(key, true, Modifiers::NONE)]);
                let _ = bar.step(vec![]);
                let _ = bar.step(vec![]);
            }
        };
        let bar = gtk();
        bar.open(0);
        hold(&bar);
        assert_eq!(*bar.ran.borrow(), ["Open"], "{key:?} on a row");
        assert_eq!(bar.shown(), NONE, "{key:?} on a row");
        assert!(on_title(&bar, 0), "{key:?} on a row");
        let _ = bar.step(vec![event(key, false, Modifiers::NONE)]);
        let _ = press(&bar, key, Modifiers::NONE);
        assert_eq!(bar.shown(), FILE, "{key:?}, pressed anew");

        let bar = gtk();
        let _ = press(&bar, Key::F10, Modifiers::NONE);
        hold(&bar);
        assert_eq!(*bar.ran.borrow(), NONE, "{key:?} on a title");
        assert_eq!(bar.shown(), FILE, "{key:?} on a title");

        let bar = gtk();
        bar.open(0);
        let _ = press(&bar, Key::ArrowDown, Modifiers::NONE);
        hold(&bar);
        assert_eq!(*bar.ran.borrow(), NONE, "{key:?} on a submenu's row");
        assert_eq!(focused(&bar), Some("One"), "{key:?} on a submenu's row");
    }
}

/// GN-89.19, GN-89.21: with the pointer on a disabled row or off the menu no row is lit, the last
/// one keeps the focus, and the menu stays open: a key goes on from it, and Enter runs it. A
/// `QMenu` has no current row then (`the_pointer_and_the_keys_share_one_highlight`).
#[test]
fn the_row_the_pointer_leaves_stays_gtks_current_one() -> TestResult {
    let away = |bar: &Bar, off: &str| -> Result<Pos2, Box<dyn std::error::Error>> {
        if off == "out" {
            return Ok(OUT);
        }
        bar.centre(off)
    };
    for off in ["Undo", "out"] {
        let bar = gtk();
        bar.open(1);
        let out = bar.to(bar.centre("Paste")?);
        assert_eq!(bar.lit(&out), ["Paste"], "{off}: on it");
        let _ = bar.to(away(&bar, off)?);
        for _ in 0..20 {
            let _ = bar.step(vec![]);
        }
        let out = bar.step(vec![]);
        assert_eq!(bar.lit(&out), NONE, "{off}");
        assert_eq!(focused(&bar), Some("Paste"), "{off}");
        assert_eq!(bar.shown(), EDIT, "{off}: open");
        let out = press(&bar, Key::ArrowUp, Modifiers::NONE);
        assert_eq!(bar.lit(&out), ["Cut"], "{off}: Up");
        let out = press(&bar, Key::ArrowDown, Modifiers::NONE);
        assert_eq!(bar.lit(&out), ["Paste"], "{off}: and back");

        let _ = bar.to(bar.centre("Cut")?);
        let _ = bar.to(away(&bar, off)?);
        let _ = press(&bar, Key::Enter, Modifiers::NONE);
        assert_eq!(*bar.ran.borrow(), ["Cut"], "{off}: Enter");
    }
    Ok(())
}

/// GN-89.20: a row runs at the release of any of the three buttons, however long it was held and
/// where the pointer has been meanwhile, if the press began on the row; let go on another row,
/// beside the menu, or begun on a disabled row, nothing runs and the menu stays open.
#[test]
fn any_button_runs_the_row_of_a_gtk_menu_it_was_pressed_on() -> TestResult {
    for by in [
        PointerButton::Primary,
        PointerButton::Secondary,
        PointerButton::Middle,
    ] {
        for (from, way, passes, runs) in [
            ("Paste", vec!["Paste"], 0, true),
            ("Paste", vec!["Paste"], 30, true),
            ("Paste", vec!["out", "Paste"], 0, true),
            ("Paste", vec!["Cut"], 0, false),
            ("Paste", vec!["out"], 0, false),
            ("Undo", vec!["Cut"], 0, false),
        ] {
            let bar = gtk();
            bar.open(1);
            let case = format!("{by:?}, {from} {way:?}, {passes}");
            let mut at = bar.centre(from)?;
            let _ = bar.to(at);
            button(&bar, at, by, true);
            for _ in 0..passes {
                let _ = bar.step(vec![]);
            }
            for to in way {
                at = if to == "out" { OUT } else { bar.centre(to)? };
                let _ = bar.to(at);
            }
            assert_eq!(*bar.ran.borrow(), NONE, "{case}: held");
            button(&bar, at, by, false);
            let _ = bar.step(vec![]);
            let (ran, shown) = if runs {
                (vec!["Paste"], vec![])
            } else {
                (vec![], EDIT.to_vec())
            };
            assert_eq!((bar.ran.take(), bar.shown()), (ran, shown), "{case}");
        }
    }
    let bar = Bar::new(&NtTheme::preset(Preset::KdeBreeze));
    bar.open(1);
    let at = bar.centre("Paste")?;
    let _ = bar.to(at);
    for down in [true, false] {
        button(&bar, at, PointerButton::Secondary, down);
    }
    assert_eq!(*bar.ran.borrow(), NONE, "kde-breeze's by the left alone");
    Ok(())
}

/// GN-89.22: a title of GTK's bar opens its menu at the press and a second press closes it, each
/// release changing nothing; the other buttons and the pointer on it open nothing.
#[test]
fn a_press_opens_and_closes_a_title_of_gtks_bar() {
    let bar = gtk();
    let at = title(&bar, 0).rect.center();
    let _ = bar.to(at);
    assert_eq!(bar.shown(), NONE, "the pointer on it");
    for by in [PointerButton::Secondary, PointerButton::Middle] {
        for down in [true, false] {
            button(&bar, at, by, down);
            assert_eq!(bar.shown(), NONE, "{by:?}, {down}");
        }
    }
    for round in 0..2 {
        for (down, shown) in [
            (true, &FILE[..]),
            (false, &FILE[..]),
            (true, &NONE[..]),
            (false, &NONE[..]),
        ] {
            button(&bar, at, PointerButton::Primary, down);
            let _ = bar.step(vec![]);
            assert_eq!(bar.shown(), shown, "round {round}, {down}");
        }
        assert!(on_title(&bar, 0), "round {round}: closed");
    }
}

/// GN-89.22, GN-89.23: F10 gives the first title the focus, from a text field too, and opens
/// nothing, and does nothing where a title has it. On a focused title Down, Up, Enter and Space
/// open its menu, the first row that can be chosen current; Left and Right go round the titles.
#[test]
fn the_keys_of_gtks_closed_bar() {
    let none = Modifiers::NONE;
    for field in [false, true] {
        let bar = gtk();
        if field {
            let id = egui::Id::unique(FIELD);
            bar.ctx.memory_mut(|m| m.request_focus(id));
            let _ = bar.step(vec![]);
        }
        let _ = press(&bar, Key::F10, none);
        assert!(on_title(&bar, 0), "F10, a field focused: {field}");
        assert_eq!(bar.shown(), NONE, "F10, a field focused: {field}");
    }
    let bar = gtk();
    let _ = press(&bar, Key::F10, none);
    for (key, on) in [
        (Key::ArrowRight, 1),
        (Key::F10, 1),
        (Key::Escape, 1),
        (Key::ArrowRight, 2),
        (Key::ArrowRight, 0),
        (Key::ArrowLeft, 2),
        (Key::ArrowLeft, 1),
    ] {
        let _ = press(&bar, key, none);
        assert!(on_title(&bar, on), "{key:?} to {on}");
        assert_eq!(bar.shown(), NONE, "{key:?}");
    }
    for key in [Key::ArrowDown, Key::ArrowUp, Key::Enter, Key::Space] {
        let bar = gtk();
        let _ = press(&bar, Key::F10, none);
        let _ = press(&bar, Key::ArrowRight, none);
        let _ = press(&bar, key, none);
        let after = (bar.shown(), focused(&bar));
        assert_eq!(after, (EDIT.to_vec(), Some("Cut")), "{key:?}");
        assert_eq!(*bar.ran.borrow(), NONE, "{key:?}");
    }

    let bar = Bar::new(&NtTheme::preset(Preset::KdeBreeze));
    let _ = press(&bar, Key::F10, none);
    assert_eq!(bar.ctx.memory(|m| m.focused()), None, "kde-breeze's F10");
}

/// GN-89.24: in an open menu of GTK's bar Left and Right on a plain row open the next title's menu
/// at that side, round the ends, its first row that can be chosen current; on a submenu's row
/// Right goes into it, where Right opens the next title's too, and Left opens the one before.
/// Left in the submenu closes it alone.
#[test]
fn left_and_right_in_gtks_open_menus() {
    let bar = gtk();
    bar.open(0);
    for (key, shown, on) in [
        (Key::ArrowRight, &EDIT[..], "Cut"),
        (Key::ArrowLeft, &FILE[..], "Open"),
        (Key::ArrowLeft, &["Zoom"][..], "Zoom"),
        (Key::ArrowRight, &FILE[..], "Open"),
        (Key::ArrowDown, &FILE[..], "Recent"),
        (Key::ArrowLeft, &["Zoom"][..], "Zoom"),
        (Key::ArrowRight, &FILE[..], "Open"),
        (Key::ArrowDown, &FILE[..], "Recent"),
        (Key::ArrowRight, &FILE_RECENT[..], "One"),
        (Key::ArrowLeft, &FILE[..], "Recent"),
        (Key::ArrowRight, &FILE_RECENT[..], "One"),
        (Key::ArrowRight, &EDIT[..], "Cut"),
    ] {
        let _ = press(&bar, key, Modifiers::NONE);
        let after = (bar.shown(), focused(&bar));
        assert_eq!(after, (shown.to_vec(), Some(on)), "{key:?} to {on}");
    }
}

/// GN-89.17, GN-89.24: Escape in a submenu closes every level of a menu of GTK's bar and its title
/// has the focus, which a second Escape leaves there; and so after a row has run, whatever had the
/// focus before the menu.
#[test]
fn a_title_of_gtks_bar_has_the_focus_after_its_menu() {
    let none = Modifiers::NONE;
    let open = || {
        let bar = gtk();
        let field = egui::Id::unique(FIELD);
        bar.ctx.memory_mut(|m| m.request_focus(field));
        let _ = bar.step(vec![]);
        bar.open(0);
        bar
    };
    let bar = open();
    let _ = press(&bar, Key::ArrowDown, none);
    let _ = press(&bar, Key::ArrowRight, none);
    assert!(bar.shown().contains(&"One"), "the submenu");
    for times in ["once", "twice"] {
        let _ = press(&bar, Key::Escape, none);
        assert_eq!(bar.shown(), NONE, "{times}");
        assert!(on_title(&bar, 0), "{times}");
    }

    let bar = open();
    let _ = press(&bar, Key::Enter, none);
    assert_eq!(*bar.ran.borrow(), ["Open"]);
    assert!(on_title(&bar, 0), "after a row has run");
}

/// GN-89.18: in a bar laid from right to left Right still goes to the title after, which stands at
/// the left, on the titles and with a menu open.
#[test]
fn right_goes_on_in_gtks_bar_from_right_to_left() {
    let theme = model("gtk_popover_menu");
    let ctx = installed_atlas(&atlas_of(&theme, |c| c.with_direction(Direction::Rtl)));
    let words = ["File", "Edit", "View"];
    let (titles, shown, clock) = (RefCell::new(Vec::new()), Cell::new(None), Cell::new(0.0));
    let step = |events: Vec<egui::Event>| {
        clock.set(clock.get() + 0.05);
        titles.borrow_mut().clear();
        shown.set(None);
        let input = egui::RawInput {
            time: Some(clock.get()),
            events,
            focused: true,
            ..Default::default()
        };
        let _ = pass(&ctx, input, |ui| {
            let _ = egui::MenuBar::new().ui(ui, |ui| {
                let from_right = egui::Layout::right_to_left(egui::Align::Center);
                ui.with_layout(from_right, |ui| {
                    for word in words {
                        let (title, _) = BarTitle::new(word).show(ui, |ui| {
                            shown.set(Some(word));
                            ui.add(Item::new("row"));
                        });
                        titles.borrow_mut().push(title);
                    }
                });
            });
        });
    };
    let key = |key: Key| {
        for pressed in [true, false] {
            step(vec![event(key, pressed, Modifiers::NONE)]);
            for _ in 0..3 {
                step(vec![]);
            }
        }
    };
    let on = || {
        let focused = ctx.memory(|m| m.focused());
        titles.borrow().iter().position(|t| Some(t.id) == focused)
    };
    step(vec![]);
    step(vec![]);
    let lefts: Vec<f32> = titles.borrow().iter().map(|t| t.rect.left()).collect();
    assert!(lefts[1] < lefts[0], "the premise: {lefts:?}");
    key(Key::F10);
    assert_eq!(on(), Some(0), "F10");
    key(Key::ArrowRight);
    assert_eq!(on(), Some(1), "Right");
    key(Key::ArrowDown);
    assert_eq!(shown.get(), Some("Edit"), "Down");
    key(Key::ArrowRight);
    assert_eq!(shown.get(), Some("View"), "Right with a menu open");
    key(Key::ArrowLeft);
    assert_eq!(shown.get(), Some("Edit"), "Left with a menu open");
}
