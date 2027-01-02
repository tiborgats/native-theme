//! A context menu over a list: the press that opens it and the keys while it
//! is open.

use iced_core::keyboard::Modifiers;
use iced_core::keyboard::key::Named;
use native_theme::{ListInteraction, MenuInteraction, MnemonicUnderline};

use super::*;

/// kde-breeze with the menus and the lists of one platform.
fn ruled(menu: MenuInteraction, list: ListInteraction) -> ResolvedTheme {
    let mut r = in_mode(kde(), Some(MnemonicUnderline::NoMnemonics));
    r.menu.interaction = Some(menu);
    r.list.interaction = Some(list);
    r
}

/// The middle of the list's row `index`.
fn row_at(window: &Window<'_>, index: usize) -> Result<Point, &'static str> {
    crate::widgets::rows::content(Layout::new(&window.node))
        .and_then(|rows| rows.children().nth(index))
        .map(|row| row.bounds().center())
        .ok_or("no row")
}

/// The rows of each selection a list hands on, in turn.
type Selections = Vec<Vec<usize>>;

/// What a list of three rows, several of which can be selected, selects of
/// them by a Ctrl+A with a context menu open over it, and whether the key was
/// taken; that it selects every row before the menu opened and once Escape
/// closed it, with no click between, is checked.
fn select_all_behind(
    menu: MenuInteraction,
    list: ListInteraction,
) -> Result<(bool, Selections), Box<dyn std::error::Error>> {
    let r = ruled(menu, list);
    let handed: Rc<RefCell<Selections>> = Rc::default();
    let push = Rc::clone(&handed);
    let rows: Vec<crate::widgets::ListRow<'static, (), iced::Renderer>> = (0..3)
        .map(|_| crate::widgets::ListRow::new(iced_widget::text("Row")))
        .collect();
    let several = crate::widgets::List::new(&r, rows, None, |_| ())?
        .selection(Vec::new(), move |rows| push.borrow_mut().push(rows))
        .id(widget::Id::new(LIST))
        .height(Length::Fill);
    let entries = vec![Entry::new(&r, "Copy").on_press_maybe(Some(()))];
    let element = Element::from(context(&r, several, entries, Vec::new())?);
    let mut window = Window::new(element, SIZE)?;
    window.focus(LIST);
    let place = Point::new(100.0, 200.0);
    let (taken, _) = send_told(&mut window, letter("a", Modifiers::CTRL), at(place));
    assert!(taken, "{list:?}: the list's with no menu open");
    assert_eq!(handed.take(), [vec![0, 1, 2]], "{list:?}");

    right_click(&mut window, place);
    assert!(context_open(&mut window).is_some(), "{list:?}: open");
    handed.borrow_mut().clear();
    let (taken, _) = send_told(&mut window, letter("a", Modifiers::CTRL), at(place));
    assert!(context_open(&mut window).is_some(), "{list:?}: still open");
    let behind = (taken, handed.take());

    escape(&mut window, place);
    assert!(context_open(&mut window).is_none(), "{list:?}: closed");
    let _ = send_told(&mut window, letter("a", Modifiers::CTRL), at(place));
    assert_eq!(handed.take(), [vec![0, 1, 2]], "{list:?}: once it closed");
    Ok(behind)
}

/// Ctrl+A with a context menu open over a list of several rows selects none
/// of them and goes on to the application untaken. Handed to the list, it
/// would select them behind the menu.
#[test]
fn an_open_menus_shortcut_is_not_the_lists() -> TestResult {
    let (menu, list) = (
        MenuInteraction::WinUiMenuFlyout,
        ListInteraction::WinUiListView,
    );
    assert_eq!(select_all_behind(menu, list)?, (false, Vec::new()));
    Ok(())
}

/// KDE's open menu has Ctrl+A alone: it does nothing, and neither the list
/// behind nor the window gets it (kde-more.md K1300).
#[test]
fn kdes_open_menu_keeps_a_shortcut_from_the_list_and_the_window() -> TestResult {
    let (menu, list) = (MenuInteraction::QMenu, ListInteraction::QtItemView);
    assert_eq!(select_all_behind(menu, list)?, (true, Vec::new()));
    Ok(())
}

/// windows.md E40: a right press on a row of WinUI's list gives the row the
/// focus and chooses nothing, and opens the context menu round the list,
/// which then has the keys; closed by Escape it leaves the focus to the
/// list, whose Down goes on from that row. Did the menu keep the press from
/// the list, the row would have no focus.
#[test]
fn a_right_press_focuses_winuis_row_and_opens_the_menu() -> TestResult {
    let r = ruled(
        MenuInteraction::WinUiMenuFlyout,
        ListInteraction::WinUiListView,
    );
    let (mut window, chosen) = context_over_list(&r, 12)?;
    let five = row_at(&window, 5)?;
    right_click(&mut window, five);
    assert!(context_open(&mut window).is_some(), "the menu opens");
    assert!(window.holds_focus(), "the list has the focus");
    let _ = key_at(&mut window, Named::ArrowDown, five);
    assert!(chosen.borrow().is_empty(), "the menu has the keys");
    escape(&mut window, five);
    assert!(context_open(&mut window).is_none(), "closed");
    assert!(window.holds_focus(), "the focus is the list's again");
    let _ = key_at(&mut window, Named::ArrowDown, five);
    assert_eq!(*chosen.borrow(), [6], "Down goes on from row 5");
    Ok(())
}
