//! A menu's keys under GTK's, AppKit's and WinUI's models (`menu.interaction` `GtkPopoverMenu`,
//! GN-27, `NsMenu`, F2I-11 and MENUS-4.7, and `WinUiMenuFlyout`, windows.md E50 to E55).

use super::*;

/// What a step of a walk does.
#[derive(Clone, Copy, Debug)]
enum Do {
    Press(Key),
    Type(&'static str),
    /// The pointer goes to the middle of the row of these words.
    Point(&'static str),
}

/// adwaita with the model `name` stated by a patch.
pub(super) fn model(name: &str) -> NtTheme {
    let patch = format!("[widgets.menu]\ninteraction = \"{name}\"\n");
    patched_theme(Preset::Adwaita, &patch)
}

/// Does each step of `walk` in the menu a click opened, with the rows it leaves lit.
fn walks(bar: &Bar, name: &str, walk: &[(Do, &[&str])]) -> TestResult {
    for (at, (step, lit)) in walk.iter().enumerate() {
        let out = match *step {
            Do::Press(key) => bar.key(key),
            Do::Type(letter) => {
                let _ = bar.step(vec![egui::Event::Text(letter.to_owned())]);
                let _ = bar.step(vec![]);
                bar.step(vec![])
            }
            Do::Point(words) => {
                let _ = bar.to(bar.centre(words)?);
                bar.step(vec![])
            }
        };
        assert_eq!(bar.lit(&out), *lit, "{name}, step {at}: {step:?}");
    }
    Ok(())
}

/// GTK's menu opens with its first row current, however it was opened; Down and Up move by one
/// row and open no submenu, Home and End do nothing; Right opens the submenu and Left closes it;
/// Escape closes the menu and its title has the focus. Without the model no row is lit at the
/// opening and Down onto "Recent" opens its submenu, as egui's.
#[test]
fn the_keys_of_a_gtk_menu() -> TestResult {
    use Do::{Point, Press};
    let bar = Bar::new(&model("gtk_popover_menu"));
    bar.open(0);
    let out = bar.step(vec![]);
    assert_eq!(bar.lit(&out), ["Open"], "as it opens");
    let walk: [(Do, &[&str]); 5] = [
        (Press(Key::ArrowDown), &["Recent"]),
        (Press(Key::ArrowDown), &["Quit"]),
        (Press(Key::ArrowUp), &["Recent"]),
        (Press(Key::End), &["Recent"]),
        (Press(Key::Home), &["Recent"]),
    ];
    walks(&bar, "GTK", &walk)?;
    assert_eq!(bar.shown(), FILE, "no submenu opened");
    let _ = bar.key(Key::ArrowRight);
    assert!(bar.shown().contains(&"One"), "Right opens the submenu");
    walks(&bar, "GTK", &[(Press(Key::ArrowLeft), &["Recent"])])?;
    assert_eq!(bar.shown(), FILE, "Left closes it");
    walks(&bar, "GTK", &[(Point("Quit"), &["Quit"])])?;

    let _ = bar.key(Key::Escape);
    assert_eq!(bar.shown(), Vec::<&str>::new(), "Escape");
    let title = bar.titles.borrow()[0].id;
    assert_eq!(bar.ctx.memory(|m| m.focused()), Some(title), "Escape");
    Ok(())
}

/// The pointer moved onto another title of the bar takes GTK's open menu there (GN-83.14), its
/// first row that can be chosen current.
#[test]
fn a_gtk_bars_open_menu_goes_with_the_pointer() {
    let bar = Bar::new(&model("gtk_popover_menu"));
    bar.open(0);
    let next = bar.titles.borrow()[1].rect.center();
    let _ = bar.to(next);
    let _ = bar.step(vec![]);
    let out = bar.step(vec![]);
    assert_eq!((bar.shown(), bar.lit(&out)), (EDIT.to_vec(), vec!["Cut"]));
}

/// AppKit's menu opens with no row current; Down goes to the first, passes over a disabled row
/// and stays on the last, where egui's goes round; a letter goes to the first row that can be
/// chosen and begins with it; the pointer on a disabled row leaves none current. Right opens the
/// submenu, its row still lit, and Left closes it.
#[test]
fn the_keys_of_an_app_kit_menu() -> TestResult {
    use Do::{Point, Press, Type};
    let bar = Bar::new(&model("ns_menu"));
    bar.open(0);
    let out = bar.step(vec![]);
    assert_eq!(bar.lit(&out), Vec::<&str>::new(), "as it opens");
    let walk: [(Do, &[&str]); 9] = [
        (Press(Key::ArrowDown), &["Open"]),
        (Press(Key::ArrowDown), &["Recent"]),
        (Press(Key::ArrowDown), &["Quit"]),
        (Press(Key::ArrowDown), &["Quit"]),
        (Type("o"), &["Open"]),
        (Type("q"), &["Quit"]),
        (Type("x"), &["Quit"]),
        (Type("o"), &["Open"]),
        (Type("r"), &["Recent"]),
    ];
    walks(&bar, "AppKit", &walk)?;
    assert_eq!(bar.shown(), FILE, "no submenu opened");
    let out = bar.key(Key::ArrowRight);
    assert!(bar.shown().contains(&"One"), "Right opens the submenu");
    assert!(bar.lit(&out).contains(&"Recent"), "its row stays lit");
    walks(&bar, "AppKit", &[(Press(Key::ArrowLeft), &["Recent"])])?;
    assert_eq!(bar.shown(), FILE, "Left closes it");
    let _ = bar.key(Key::Escape);
    assert_eq!(bar.shown(), Vec::<&str>::new(), "Escape");

    bar.open(1);
    let walk: [(Do, &[&str]); 5] = [
        (Press(Key::ArrowDown), &["Cut"]),
        (Type("u"), &["Cut"]),
        (Point("Paste"), &["Paste"]),
        (Point("Undo"), &[]),
        (Type("c"), &["Cut"]),
    ];
    walks(&bar, "AppKit, a disabled row", &walk)
}

/// The row that has the focus.
pub(super) fn focused(bar: &Bar) -> Option<&'static str> {
    let rows = bar.rows.borrow();
    let row = rows.iter().find(|(_, row)| row.has_focus());
    row.map(|(words, _)| *words)
}

/// The passes of a release of `key`.
fn release(bar: &Bar, key: Key) {
    let _ = bar.step(vec![event(key, false, egui::Modifiers::NONE)]);
    for _ in 0..3 {
        let _ = bar.step(vec![]);
    }
}

pub(super) fn event(key: Key, pressed: bool, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
}

/// WinUI's menu opens with the focus on its first row (windows.md E53), lit by no key; Down and
/// Up go over the separator and round the ends (E50), Home, End and a letter do nothing (E50,
/// E51); Right opens the submenu with its first row in focus, Left and Escape close it alone
/// (E52), where egui's Escape closes the bar's menu too; the pointer lights its row and the focus
/// stays (E54); Escape in the menu itself gives its title the focus (W-76).
#[test]
fn the_keys_of_a_win_ui_menu() -> TestResult {
    let bar = Bar::new(&model("win_ui_menu_flyout"));
    bar.open(0);
    let out = bar.step(vec![]);
    assert_eq!((bar.shown(), focused(&bar)), (FILE.to_vec(), Some("Open")));
    assert_eq!(bar.lit(&out), Vec::<&str>::new(), "as it opens");
    for (key, on) in [
        (Key::ArrowDown, "Recent"),
        (Key::ArrowDown, "Quit"),
        (Key::ArrowDown, "Open"),
        (Key::ArrowUp, "Quit"),
        (Key::Home, "Quit"),
        (Key::ArrowUp, "Recent"),
        (Key::End, "Recent"),
        (Key::ArrowLeft, "Recent"),
    ] {
        let _ = bar.key(key);
        assert_eq!(focused(&bar), Some(on), "{key:?}");
        assert_eq!(bar.shown(), FILE, "{key:?}");
    }
    let _ = bar.step(vec![egui::Event::Text("q".to_owned())]);
    let _ = bar.step(vec![]);
    assert_eq!(focused(&bar), Some("Recent"), "a letter");

    for close in [Key::ArrowLeft, Key::Escape] {
        let _ = bar.key(Key::ArrowRight);
        assert_eq!(focused(&bar), Some("One"), "Right, before {close:?}");
        let _ = bar.key(close);
        let after = (bar.shown(), focused(&bar));
        assert_eq!(after, (FILE.to_vec(), Some("Recent")), "{close:?}");
    }

    let _ = bar.to(bar.centre("Quit")?);
    let out = bar.step(vec![]);
    assert_eq!(
        (bar.lit(&out), focused(&bar)),
        (vec!["Quit"], Some("Recent"))
    );

    let _ = bar.key(Key::Escape);
    assert_eq!(bar.shown(), Vec::<&str>::new(), "Escape");
    let title = bar.titles.borrow()[0].id;
    assert_eq!(bar.ctx.memory(|m| m.focused()), Some(title), "Escape");
    Ok(())
}

/// WinUI's Enter and Space run a row at the key's release (windows.md E51), not at the press as
/// egui does, and close the menu; another key pressed between the two calls it off.
#[test]
fn a_win_ui_menus_row_runs_at_the_keys_release() {
    for key in [Key::Enter, Key::Space] {
        let bar = Bar::new(&model("win_ui_menu_flyout"));
        bar.open(0);
        let _ = bar.step(pressed(key).events);
        let _ = bar.step(vec![]);
        assert_eq!(bar.ran.borrow().len(), 0, "{key:?}, held");
        let _ = bar.key(Key::ArrowDown);
        release(&bar, key);
        assert_eq!(bar.ran.borrow().len(), 0, "{key:?}, called off");
        assert_eq!(bar.shown(), FILE, "{key:?}, called off");

        let _ = bar.key(Key::ArrowDown);
        let _ = bar.step(pressed(key).events);
        release(&bar, key);
        assert_eq!(*bar.ran.borrow(), ["Quit"], "{key:?}");
        assert_eq!(bar.shown(), Vec::<&str>::new(), "{key:?}");
    }
}

/// Any key pressed after Enter calls the row off, one the menu does not read in the same pass and
/// one that does nothing in the menu, and one pressed before it does not (E51). Were the keys
/// taken out of the input counted before the others, X would come before Enter and "Open" run;
/// were Left used before it is heard, the same.
#[test]
fn a_key_after_enter_calls_a_win_ui_row_off() {
    let press = |key| event(key, true, egui::Modifiers::NONE);
    for (passes, runs) in [
        (vec![vec![press(Key::Enter), press(Key::X)]], false),
        (vec![vec![press(Key::X), press(Key::Enter)]], true),
        (
            vec![vec![press(Key::Enter)], vec![press(Key::ArrowLeft)]],
            false,
        ),
    ] {
        let bar = Bar::new(&model("win_ui_menu_flyout"));
        bar.open(0);
        let case = format!("{passes:?}");
        for events in passes {
            let _ = bar.step(events);
        }
        release(&bar, Key::Enter);
        assert_eq!(bar.ran.borrow().len(), usize::from(runs), "{case}");
    }
}

/// WinUI's bar (windows.md E55): a title opens at the press and stays open at its release, where
/// egui's opens at the release; on a focused title Left and Right go round the titles and Down
/// opens; in the open menu they open the next title's, but not on the row of a submenu.
#[test]
fn the_keys_and_the_press_of_a_win_ui_bar() {
    let bar = Bar::new(&model("win_ui_menu_flyout"));
    let title = |n: usize| bar.titles.borrow()[n].clone();
    let at = title(0).rect.center();
    let _ = bar.to(at);
    for down in [true, false] {
        let _ = bar.step(vec![egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: down,
            modifiers: egui::Modifiers::NONE,
        }]);
        let _ = bar.step(vec![]);
        let _ = bar.step(vec![]);
        assert_eq!(bar.shown(), FILE, "pressed: {down}");
    }
    let _ = bar.key(Key::Escape);

    let on = |n: usize| bar.ctx.memory(|m| m.focused()) == Some(title(n).id);
    assert!(on(0), "Escape");
    let _ = bar.key(Key::ArrowRight);
    assert!(on(1), "Right");
    let _ = bar.key(Key::ArrowLeft);
    let _ = bar.key(Key::ArrowLeft);
    assert!(on(2), "Left round the end");
    let _ = bar.key(Key::ArrowDown);
    assert_eq!((bar.shown(), focused(&bar)), (vec!["Zoom"], Some("Zoom")));

    let _ = bar.key(Key::ArrowRight);
    assert_eq!((bar.shown(), focused(&bar)), (FILE.to_vec(), Some("Open")));
    let _ = bar.key(Key::ArrowDown);
    let _ = bar.key(Key::ArrowLeft);
    let after = (bar.shown(), focused(&bar));
    assert_eq!(after, (FILE.to_vec(), Some("Recent")), "on a submenu's row");
    let _ = bar.key(Key::ArrowRight);
    let _ = bar.key(Key::ArrowRight);
    assert_eq!((bar.shown(), focused(&bar)), (EDIT.to_vec(), Some("Cut")));
}

/// An open menu has the keyboard alone: a key its model does not read, a letter, and Enter with
/// no row current reach neither the text field behind it nor the application, which Ctrl+S does;
/// without it the field takes the text it has the focus for.
#[test]
fn an_open_menus_keys_go_to_nothing_behind_it() {
    for name in ["gtk_popover_menu", "ns_menu", "win_ui_menu_flyout"] {
        let bar = Bar::new(&model(name));
        bar.open(0);
        let field = egui::Id::unique(FIELD);
        bar.ctx.memory_mut(|m| m.request_focus(field));
        let _ = bar.step(vec![]);
        assert_eq!(bar.ctx.memory(|m| m.focused()), Some(field), "{name}");
        let none = egui::Modifiers::NONE;
        for (key, modifiers) in [
            (Key::Home, none),
            (Key::Tab, none),
            (Key::Enter, none),
            (Key::X, none),
            (Key::ArrowDown, egui::Modifiers::SHIFT),
            (Key::ArrowDown, egui::Modifiers::CTRL),
        ] {
            if name == "gtk_popover_menu" && (key == Key::Tab || modifiers.ctrl) {
                // Down there (GN-89.15, GN-89.16)
                continue;
            }
            let _ = bar.step(vec![event(key, true, modifiers)]);
            let seen = bar.ctx.input(|i| i.key_pressed(key));
            assert!(!seen, "{name}: {key:?} with {modifiers:?}");
        }
        let _ = bar.step(vec![egui::Event::Text("x".to_owned())]);
        assert_eq!(*bar.words.borrow(), "", "{name}");
        assert_eq!(bar.ran.borrow().len(), 0, "{name}");
        assert_eq!(bar.shown(), FILE, "{name}");
        let _ = bar.step(vec![event(Key::S, true, egui::Modifiers::CTRL)]);
        assert!(bar.ctx.input(|i| i.key_pressed(Key::S)), "{name}: Ctrl+S");

        let _ = bar.key(Key::ArrowDown);
        assert_eq!(focused(&bar), Some("Open"), "{name}: Down from behind");
        let _ = bar.key(Key::Escape);
        assert_eq!(bar.shown(), Vec::<&str>::new(), "{name}: Escape");
    }
}

/// A row Enter runs under GTK's and AppKit's models closes the menu, as a click on it does;
/// egui's stays open.
#[test]
fn a_row_enter_runs_closes_the_menu() {
    for name in ["gtk_popover_menu", "ns_menu"] {
        let bar = Bar::new(&model(name));
        bar.open(1);
        let _ = bar.key(Key::ArrowDown);
        let _ = bar.key(Key::Enter);
        assert_eq!(bar.ran.borrow().len(), 1, "{name}");
        assert_eq!(bar.shown(), Vec::<&str>::new(), "{name}");
    }
}

/// Where the theme states no model a menu's opening gives no row the focus, a letter goes
/// nowhere and Escape gives no widget the focus.
#[test]
fn a_silent_themes_menu_is_eguis() -> TestResult {
    let bar = Bar::new(&NtTheme::preset(Preset::Ios13));
    bar.open(0);
    let out = bar.step(vec![]);
    assert_eq!(bar.lit(&out), Vec::<&str>::new(), "as it opens");
    walks(&bar, "silent", &[(Do::Type("q"), &[])])?;
    let _ = bar.key(Key::Escape);
    assert_eq!(bar.shown(), Vec::<&str>::new(), "Escape");
    assert_eq!(bar.ctx.memory(|m| m.focused()), None, "Escape");
    Ok(())
}
