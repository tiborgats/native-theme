//! A menu's keys under GTK's and AppKit's models (`menu.interaction` `GtkPopoverMenu`, GN-27, and
//! `NsMenu`, F2I-11 and MENUS-4.7).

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
fn model(name: &str) -> NtTheme {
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

/// Where the theme states no model a menu's opening gives no row the focus, a letter goes
/// nowhere and Escape gives no widget the focus.
#[test]
fn a_silent_themes_menu_is_eguis() -> TestResult {
    let bar = Bar::new(&NtTheme::preset(Preset::Adwaita));
    bar.open(0);
    let out = bar.step(vec![]);
    assert_eq!(bar.lit(&out), Vec::<&str>::new(), "as it opens");
    walks(&bar, "silent", &[(Do::Type("q"), &[])])?;
    let _ = bar.key(Key::Escape);
    assert_eq!(bar.shown(), Vec::<&str>::new(), "Escape");
    assert_eq!(bar.ctx.memory(|m| m.focused()), None, "Escape");
    Ok(())
}
