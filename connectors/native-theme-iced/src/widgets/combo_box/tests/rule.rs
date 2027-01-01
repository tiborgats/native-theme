//! The keys of an editable combo box by the platform
//! `combo_box.interaction` names.

use iced_core::keyboard::key::Named;
use native_theme::ComboBoxInteraction;

use super::*;

/// Focused, its text Charlie, AppKit's box stays closed until Down opens
/// it; Alt+Down, F4 and typing do not (F2I-5.2), and no key chooses while
/// it is closed. Where no interaction is stated, and under GTK's, which has
/// no such box, the list shows with the focus, as iced's own; without the
/// rule AppKit's would too.
#[test]
fn closed_keys_open_or_type_by_platform() -> TestResult {
    let all: Vec<String> = ["Alpha", "Bravo", "Charlie", "Delta", "Echo"]
        .map(str::to_owned)
        .to_vec();
    for (interaction, follows) in [
        (Some(ComboBoxInteraction::NsPopUpButton), false),
        (Some(ComboBoxInteraction::GtkDropDown), true),
        (None, true),
    ] {
        let mut r = kde();
        r.combo_box.interaction = interaction;
        if !follows {
            // AppKit's field alone would take Down to the text's end.
            r.input.interaction = Some(native_theme::InputInteraction::NsTextField);
        }
        for (name, event) in k185_keys() {
            let (typed, picked) = (Picked::default(), Picked::default());
            let ours = combo_box(&r, &all, "Charlie", &typed, &picked)?;
            let mut window = Window::new(framed(ours, None), SIZE)?;
            window.focus(ID);
            let _ = window.redraw_at(Instant::now());
            let what = format!("{interaction:?}, {name}");
            assert_eq!(is_open(&window), follows, "{what}: at the focus");
            if follows {
                continue;
            }
            let captured = send(&mut window, event, mouse::Cursor::Unavailable);
            assert_eq!(is_open(&window), name == "Down", "{what}: open");
            assert!(captured || name != "Down", "{what}: passed on");
            let types = matches!(name, "Space" | "D");
            assert_eq!(!typed.borrow().is_empty(), types, "{what}: typed");
            assert!(picked.borrow().is_empty(), "{what}: chose");
        }
    }
    Ok(())
}

/// AppKit's list open on the text's row: Down moves and stops at the last,
/// a letter is typed and leaves it open, Escape closes it, Enter takes the
/// row once, and the field keeps the focus through all.
#[test]
fn appkits_open_list_moves_and_takes() -> TestResult {
    let all = fruit();
    let mut r = kde();
    r.combo_box.interaction = Some(ComboBoxInteraction::NsPopUpButton);
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "Banana", &typed, &picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    window.focus(ID);
    let current = |window: &Window<'_>| state(window).and_then(|s| s.list.current.get());
    assert!(named(&mut window, Named::ArrowDown));
    assert_eq!(current(&window), Some(1), "opened on Banana");
    assert!(letter(&mut window, "x"));
    assert_eq!(typed.borrow().len(), 1);
    assert!(is_open(&window), "a letter closes nothing");
    for _ in 0..2 {
        assert!(named(&mut window, Named::ArrowDown));
        assert_eq!(current(&window), Some(2));
    }
    assert!(named(&mut window, Named::Escape));
    assert!(!is_open(&window), "Escape");
    assert!(picked.borrow().is_empty());
    assert!(named(&mut window, Named::ArrowDown));
    assert!(named(&mut window, Named::ArrowUp));
    assert!(named(&mut window, Named::Enter));
    assert!(!is_open(&window), "Enter");
    assert_eq!(*picked.borrow(), ["Apple"]);
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    Ok(())
}
