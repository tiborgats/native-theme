//! A list's keys and presses under WinUI's model (`list.interaction` `WinUiListView`; windows.md
//! E35 to E44).

use super::*;

const WIN_UI: &str = "[widgets.list]\ninteraction = \"win_ui_list_view\"\n";

/// A press of `key` with `held`, and its release in a pass after it.
fn tapped(window: &Window, held: egui::Modifiers, key: egui::Key) {
    window.with(held, pressed(key));
    let mut input = pressed(key);
    for event in &mut input.events {
        if let egui::Event::Key { pressed, .. } = event {
            *pressed = false;
        }
    }
    window.settle(input);
}

/// Each key from the row 4, clicked before, one row selected at a time (E36, E38, E39). Without
/// the arm every key leaves the row 4, or none, selected.
#[test]
fn each_key_selects_as_win_ui_reads() -> TestResult {
    use egui::{Key, Modifiers};
    let (none, ctrl) = (Modifiers::NONE, Modifiers::CTRL);
    for (key, held, want) in [
        (Key::ArrowDown, none, vec![5]),
        (Key::ArrowUp, none, vec![3]),
        (Key::Home, none, vec![0]),
        (Key::End, none, vec![11]),
        (Key::ArrowLeft, none, vec![4]),
        (Key::ArrowRight, none, vec![4]),
        (Key::ArrowDown, ctrl, vec![4]),
        (Key::Enter, none, vec![4]),
        (Key::Space, none, vec![4]),
        (Key::Space, ctrl, vec![]),
        (Key::Space, Modifiers::ALT, vec![4]),
        (Key::A, ctrl, vec![4]),
    ] {
        let window = Window::new(WIN_UI, Some(Selection::Row), 480.0);
        window.click(4, none)?;
        assert_eq!(window.selected(), [4], "the click");
        tapped(&window, held, key);
        assert_eq!(window.selected(), want, "{key:?} with {held:?}");
    }
    let window = Window::new(WIN_UI, Some(Selection::Row), 480.0);
    window.click(4, none)?;
    window.typed("a", 10.0);
    assert_eq!(window.selected(), [4], "a letter");
    Ok(())
}

/// E36, E38: Ctrl+Down moves the focus alone, and Enter, Space and Ctrl+Space then select the
/// row it went to; Ctrl+Space held down turns it over once. Were the focus not kept, the row 4
/// would stay selected.
#[test]
fn the_row_ctrl_moved_the_focus_to_is_selected() -> TestResult {
    use egui::{Key, Modifiers};
    for (key, held) in [
        (Key::Enter, Modifiers::NONE),
        (Key::Space, Modifiers::NONE),
        (Key::Space, Modifiers::CTRL),
    ] {
        let window = Window::new(WIN_UI, Some(Selection::Row), 480.0);
        window.click(4, Modifiers::NONE)?;
        tapped(&window, Modifiers::CTRL, Key::ArrowDown);
        assert_eq!(window.selected(), [4]);
        window.with(held, pressed(key));
        // the key is not let go: egui reads its next press as a repeat
        window.with(held, pressed(key));
        assert_eq!(window.selected(), [5], "{key:?} with {held:?}");
    }
    Ok(())
}

/// E37: a page down goes to the last row wholly shown, the next one a page on, and a page up to
/// the first. Were a page counted from the focused row, the first one would end elsewhere.
#[test]
fn a_page_ends_at_the_last_row_wholly_shown() -> TestResult {
    use egui::{Key, Modifiers};
    let window = Window::new(WIN_UI, Some(Selection::Row), 200.0);
    let first = window.row(0)?;
    window.click(1, Modifiers::NONE)?;
    let whole = (0..ROWS.len())
        .filter_map(|row| window.row(row).ok())
        .filter(|row| row.bottom() <= first.top() + 200.0)
        .count();
    assert!(whole > 2 && whole < ROWS.len(), "{whole} rows in view");
    tapped(&window, Modifiers::NONE, Key::PageDown);
    let last = window.selected();
    assert!(
        last.iter()
            .all(|row| *row + 1 == whole || *row + 2 == whole),
        "{last:?} of {whole}"
    );
    tapped(&window, Modifiers::NONE, Key::PageDown);
    assert!(window.selected() > last, "a page further");
    tapped(&window, Modifiers::NONE, Key::PageUp);
    tapped(&window, Modifiers::NONE, Key::PageUp);
    tapped(&window, Modifiers::NONE, Key::PageUp);
    assert_eq!(window.selected(), [0]);
    Ok(())
}

/// E40: the press shows, the release selects and gives the focus; Ctrl turns the row over, the
/// one selected too; the right button gives its row the focus and selects nothing. Were the arm
/// AppKit's, the press would select.
#[test]
fn a_release_selects_and_the_right_button_gives_the_focus() -> TestResult {
    let window = Window::new(WIN_UI, Some(Selection::Row), 480.0);
    let at = window.row(4)?.center();
    window.settle(pointer(at, true));
    assert!(window.selected().is_empty(), "the press");
    window.settle(pointer(at, false));
    assert_eq!(window.selected(), [4], "the release");
    assert!(window.in_list(), "the focus");
    window.click(4, egui::Modifiers::CTRL)?;
    assert!(window.selected().is_empty(), "Ctrl on the selected row");
    window.click(4, egui::Modifiers::CTRL)?;
    assert_eq!(window.selected(), [4], "and again");
    let at = window.row(7)?.center();
    for down in [true, false] {
        let mut input = pointer(at, down);
        for event in &mut input.events {
            if let egui::Event::PointerButton { button, .. } = event {
                *button = egui::PointerButton::Secondary;
            }
        }
        window.settle(input);
    }
    assert_eq!(window.selected(), [4], "the right button");
    tapped(&window, egui::Modifiers::NONE, egui::Key::ArrowDown);
    assert_eq!(window.selected(), [8], "the keys start from its row");
    Ok(())
}

/// E43: where several rows are selected Shift selects the range from the anchor, the rest
/// cleared, or kept with Ctrl, Ctrl with a click or Space turns one row over, and Ctrl+A selects
/// every row, or none. Were the clicks the table's own rule, Shift with Ctrl would do nothing.
#[test]
fn several_rows_are_selected_as_win_ui_reads() -> TestResult {
    use egui::{Key, Modifiers};
    let (none, ctrl, shift) = (Modifiers::NONE, Modifiers::CTRL, Modifiers::SHIFT);
    let both = Modifiers::CTRL | Modifiers::SHIFT;
    let window = Window::new(WIN_UI, Some(Selection::Rows), 480.0);
    window.click(2, none)?;
    window.click(4, shift)?;
    assert_eq!(window.selected(), [2, 3, 4], "Shift and a click");
    tapped(&window, shift, Key::ArrowDown);
    assert_eq!(window.selected(), [2, 3, 4, 5], "Shift+Down");
    window.click(8, ctrl)?;
    assert_eq!(window.selected(), [2, 3, 4, 5, 8], "Ctrl and a click");
    window.click(9, both)?;
    assert_eq!(window.selected(), [2, 3, 4, 5, 8, 9], "Ctrl and Shift");
    window.click(10, shift)?;
    assert_eq!(window.selected(), [8, 9, 10], "Shift clears the rest");
    tapped(&window, ctrl, Key::Space);
    assert_eq!(window.selected(), [8, 9], "Ctrl+Space");
    tapped(&window, ctrl, Key::A);
    assert_eq!(window.selected().len(), ROWS.len(), "Ctrl+A");
    tapped(&window, ctrl, Key::A);
    assert!(window.selected().is_empty(), "Ctrl+A again");
    Ok(())
}

/// E41: Tab goes to the selected row, also where the focus had left it by Ctrl, and out of the
/// list. Were the current row kept, Down would go on from the row 5.
#[test]
fn tab_goes_to_the_selected_row() -> TestResult {
    use egui::{Key, Modifiers};
    let window = Window::new(WIN_UI, Some(Selection::Row), 480.0);
    window.click(4, Modifiers::NONE)?;
    tapped(&window, Modifiers::CTRL, Key::ArrowDown);
    tapped(&window, Modifiers::NONE, Key::Tab);
    assert_eq!(window.focused(), window.after.get(), "Tab leaves");
    tapped(&window, Modifiers::SHIFT, Key::Tab);
    assert!(window.in_list(), "Shift+Tab comes back");
    tapped(&window, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(window.selected(), [5]);
    Ok(())
}

/// E35: the row that takes the focus as Tab enters a list is scrolled into view, one the
/// application selected far below the rows in view too. Were the focus alone kept for it, the
/// list would stay at its start and the row not be laid.
#[test]
fn tab_scrolls_the_row_that_takes_the_focus_into_view() -> TestResult {
    let high = 100.0;
    let window = Window::new(WIN_UI, None, high);
    let top = window.row(0)?.top();
    assert!(window.row(9).is_err(), "the row 9 is out of view");
    window.shown.set(Some(9));
    if let Some(before) = window.before.get() {
        window.ctx.memory_mut(|m| m.request_focus(before));
    }
    window.settle(idle());
    assert!(window.row(9).is_err(), "selected, out of view");
    window.settle(pressed(egui::Key::Tab));
    let row = window.row(9)?;
    assert!(
        row.top() > top - 1.0 && row.bottom() < top + high + 1.0,
        "{row:?} from {top}"
    );
    assert!(window.in_list(), "the row has the focus");
    Ok(())
}

/// E107: with no row selected Shift+Tab goes to the first row, and later to the one that had the
/// focus last, selecting none. Were none current, Down would select the row 0, and Enter none.
#[test]
fn tab_with_no_row_selected_goes_to_the_row_that_had_the_focus_last() {
    use egui::{Key, Modifiers};
    let window = Window::new(WIN_UI, Some(Selection::Row), 480.0);
    let back = || {
        if let Some(after) = window.after.get() {
            window.ctx.memory_mut(|m| m.request_focus(after));
        }
        window.settle(idle());
        tapped(&window, Modifiers::SHIFT, Key::Tab);
        assert!(window.in_list(), "Shift+Tab");
        assert!(window.selected().is_empty(), "Shift+Tab");
    };
    back();
    for _ in 0..2 {
        tapped(&window, Modifiers::CTRL, Key::ArrowDown);
    }
    back();
    tapped(&window, Modifiers::NONE, Key::Enter);
    assert_eq!(window.selected(), [2]);

    let window = Window::new(WIN_UI, Some(Selection::Row), 480.0);
    if let Some(before) = window.before.get() {
        window.ctx.memory_mut(|m| m.request_focus(before));
    }
    window.settle(idle());
    tapped(&window, Modifiers::NONE, Key::Tab);
    tapped(&window, Modifiers::NONE, Key::ArrowDown);
    assert_eq!(window.selected(), [1], "from the first row");
}

/// E44: Shift+F10 asks for the menu at its press and the Menu key at its release, at the focused
/// row. Were the Menu key read as KDE's, its press would ask.
#[test]
fn the_menu_keys_ask_at_the_focused_row() -> TestResult {
    let window = Window::new(WIN_UI, Some(Selection::Row), 480.0);
    window.click(4, egui::Modifiers::NONE)?;
    let row = window.row(4)?;
    let asked = |input: egui::RawInput| {
        window.pass(input);
        let point = window.out.borrow().menu_key_point;
        point.is_some_and(|point| row.contains(point))
    };
    assert!(!asked(pressed(egui::Key::Menu)), "the Menu key's press");
    let mut input = pressed(egui::Key::Menu);
    for event in &mut input.events {
        if let egui::Event::Key { pressed, .. } = event {
            *pressed = false;
        }
    }
    assert!(asked(input), "its release");
    let mut input = pressed(egui::Key::F10);
    for event in &mut input.events {
        if let egui::Event::Key { modifiers, .. } = event {
            *modifiers = egui::Modifiers::SHIFT;
        }
    }
    assert!(asked(input), "Shift+F10");
    Ok(())
}
