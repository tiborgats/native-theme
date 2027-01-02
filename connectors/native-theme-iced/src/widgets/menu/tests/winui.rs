//! The keys and the presses of WinUI's menus and menu bar
//! (`menu.interaction` `WinUiMenuFlyout`).

use iced_core::keyboard::Modifiers;
use iced_core::keyboard::key::{self, Named};
use native_theme::{ListInteraction, MenuInteraction, MnemonicUnderline};

use super::*;
use crate::widgets::drop_down::tests::key_event;

mod focus;

/// kde-breeze with WinUI's menus and no mnemonics.
fn ruled() -> ResolvedTheme {
    let mut r = in_mode(kde(), Some(MnemonicUnderline::NoMnemonics));
    r.menu.interaction = Some(MenuInteraction::WinUiMenuFlyout);
    r
}

fn press(named: Named) -> Event {
    key_event(keyboard::Key::Named(named), None, false)
}

fn release(named: Named) -> Event {
    Event::Keyboard(keyboard::Event::KeyReleased {
        key: keyboard::Key::Named(named),
        modified_key: keyboard::Key::Named(named),
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: Modifiers::empty(),
    })
}

/// What an event leaves: each open submenu's row and the focused row of the
/// deepest menu, the event used up; the menu closed with this many messages
/// published; nothing changed, a key's release, whoever has it; or the
/// event gone on, nothing changed.
#[derive(Clone, Debug, PartialEq)]
enum Left {
    At(Vec<usize>, Option<usize>),
    Closed(usize),
    Kept,
    GoesOn,
}

/// The rows of every case: New, Recent (One, Two), a separator, a disabled
/// row and Close.
fn rows(r: &ResolvedTheme) -> Vec<Entry<'static, (), iced::Renderer>> {
    let row = |label: &'static str| Entry::new(r, label).on_press_maybe(Some(()));
    vec![
        row("New"),
        Entry::new(r, "Recent").submenu(vec![row("One"), row("Two")]),
        separator(r),
        Entry::new(r, "Disabled"),
        row("Close"),
    ]
}

/// Each key in turn in one open menu whose first row has the focus, and
/// what it leaves (windows.md E50 to E52). Right on a row of a submenu is
/// not read and does nothing.
fn cases() -> Vec<(Event, Left)> {
    use self::Left::{At, Closed, GoesOn, Kept};
    let top = |row: usize| At(Vec::new(), Some(row));
    let sub = |row: usize| At(vec![1], Some(row));
    vec![
        (press(Named::ArrowDown), top(1)),
        (press(Named::ArrowDown), top(4)),
        (press(Named::ArrowDown), top(0)),
        (press(Named::ArrowUp), top(4)),
        (press(Named::ArrowUp), top(1)),
        (press(Named::Home), top(1)),
        (press(Named::End), top(1)),
        (press(Named::PageDown), top(1)),
        (press(Named::Tab), top(1)),
        (letter("n", Modifiers::empty()), top(1)),
        (letter("s", Modifiers::CTRL), GoesOn),
        (press(Named::ArrowRight), sub(0)),
        (press(Named::ArrowUp), sub(1)),
        (press(Named::ArrowRight), sub(1)),
        (press(Named::ArrowLeft), top(1)),
        (press(Named::Enter), sub(0)),
        (release(Named::Enter), Kept),
        (press(Named::Escape), top(1)),
        (press(Named::Space), sub(0)),
        (press(Named::ArrowLeft), top(1)),
        (press(Named::ArrowUp), top(0)),
        // Another key between the press and the release drops the press.
        (press(Named::Enter), top(0)),
        (press(Named::Home), top(0)),
        (release(Named::Enter), Kept),
        (press(Named::Space), top(0)),
        (release(Named::Space), Closed(1)),
    ]
}

/// The open menus' rows the focus leads in the context menu of `window`.
fn context_led(window: &Window<'_>) -> Result<(Vec<usize>, Option<usize>), &'static str> {
    fn find(tree: &Tree) -> Option<(Vec<usize>, Option<usize>)> {
        if tree.tag == tree::Tag::of::<ContextWait>() {
            let wait = tree.state.downcast_ref::<ContextWait>();
            let rows = wait.branches.iter().map(|branch| branch.row).collect();
            return Some((rows, wait.keyed.flatten()));
        }
        tree.children.iter().find_map(find)
    }
    find(&window.tree).ok_or("no context menu")
}

/// What the bar of `window` keeps: whether the focused row's ring shows,
/// and the title that has the focus with no menu open.
fn bar_kept(window: &Window<'_>) -> Result<(bool, Option<usize>), &'static str> {
    fn find(tree: &Tree) -> Option<(bool, Option<usize>)> {
        if tree.tag == tree::Tag::of::<Wait>() {
            let wait = tree.state.downcast_ref::<Wait>();
            return Some((wait.focused.shown, wait.at));
        }
        tree.children.iter().find_map(find)
    }
    find(&window.tree).ok_or("no bar")
}

/// Every key of [`cases`], in a bar's menu and in a context menu. Without
/// the rule every key goes on and no row has the focus.
#[test]
fn an_open_menu_takes_winuis_keys() -> TestResult {
    let r = ruled();
    for in_bar in [true, false] {
        let place = Point::new(400.0, 300.0);
        let (mut window, from) = if in_bar {
            let element = bar(&r, vec![(title("File"), rows(&r))])?;
            let mut window = Window::new(framed(element, None), SIZE)?;
            let file = titles(&window).first().ok_or("no File")?.center();
            let _ = click(&mut window, file);
            (window, file)
        } else {
            let mut window = context_window_of(&r, rows(&r))?;
            right_click(&mut window, Point::new(100.0, 80.0));
            hover(&mut window, place);
            (window, place)
        };
        let led = |window: &Window<'_>| {
            if in_bar {
                current(window)
            } else {
                context_led(window)
            }
        };
        let _ = shot(&mut window, at(from));
        let mut was = (Vec::new(), Some(0));
        assert_eq!(led(&window)?, was, "in a bar {in_bar}: the menu opens");
        for (step, (event, left)) in cases().into_iter().enumerate() {
            let what = format!("in a bar {in_bar}, step {step}, {event:?}");
            let (captured, told) = send_told(&mut window, event, at(from));
            let _ = shot(&mut window, at(from));
            let menus = if in_bar {
                open(&mut window).len()
            } else {
                context_menus(&mut window).len()
            };
            match left {
                Left::At(rows, row) => {
                    assert_eq!((captured, told), (true, 0), "{what}");
                    assert_eq!(menus, rows.len() + 1, "{what}");
                    was = (rows, row);
                }
                Left::Closed(published) => {
                    assert_eq!((captured, told, menus), (true, published, 0), "{what}");
                    continue;
                }
                Left::Kept => assert_eq!(told, 0, "{what}"),
                Left::GoesOn => assert_eq!((captured, told), (false, 0), "{what}"),
            }
            assert_eq!(led(&window)?, was, "{what}");
        }
    }
    Ok(())
}

/// The submenu keys do not turn round right to left (E52), where KDE's do.
#[test]
fn right_to_left_right_still_opens_a_submenu() -> TestResult {
    let mut r = ruled();
    r.context.direction = native_theme::Direction::Rtl;
    let mut window = context_window_of(&r, rows(&r))?;
    right_click(&mut window, Point::new(300.0, 80.0));
    let away = Point::new(20.0, 380.0);
    hover(&mut window, away);
    for (key, rows) in [
        (Named::ArrowDown, None),
        (Named::ArrowLeft, None),
        (Named::ArrowRight, Some(1)),
        (Named::ArrowLeft, None),
    ] {
        let _ = key_at(&mut window, key, away);
        assert_eq!(context_led(&window)?.0.first().copied(), rows, "{key:?}");
    }
    Ok(())
}

/// The bar's titles (E55): File, Empty without entries, and View. A title
/// opens at the press, its first row focused and not shown so (E53), which
/// a key shows; Right from a plain row goes to the next title, which opens,
/// or has the focus where it is empty and opens nothing, round at the ends;
/// Escape gives the focus to the title, where Left and Right move it and
/// Down, Enter and Space open. `iced_aw` opens a title at the release and
/// takes no key.
#[test]
fn a_menu_bar_takes_winuis_keys_and_opens_at_the_press() -> TestResult {
    let r = ruled();
    let view = vec![Entry::new(&r, "Zoom").on_press_maybe(Some(()))];
    let menus = vec![
        (title("File"), rows(&r)),
        (title("Empty"), Vec::new()),
        (title("View"), view),
    ];
    let mut window = Window::new(framed(bar(&r, menus)?, None), SIZE)?;
    let [file, empty, _] = titles(&window)[..] else {
        return Err("not three titles".into());
    };
    let off = Point::new(400.0, 380.0);
    press_at(&mut window, empty.center());
    assert_eq!(open(&mut window).len(), 0, "the empty title pressed");
    hover(&mut window, file.center());
    press_at(&mut window, file.center());
    assert_eq!(open(&mut window).len(), 1, "File pressed");
    let left = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let _ = send(&mut window, left, at(file.center()));
    let _ = shot(&mut window, at(file.center()));
    assert_eq!(open(&mut window).len(), 1, "File released");
    assert_eq!(current(&window)?, (Vec::new(), Some(0)));
    assert!(!bar_kept(&window)?.0, "the pointer's menu shows no focus");
    for (step, (key, title, at_title, menus)) in [
        (Named::ArrowUp, Some(0), None, 1),
        // From File past its first title to View, and on to File.
        (Named::ArrowLeft, Some(2), None, 1),
        (Named::ArrowRight, Some(0), None, 1),
        // Empty opens nothing and has the focus.
        (Named::ArrowRight, None, Some(1), 0),
        (Named::ArrowDown, None, Some(1), 0),
        (Named::ArrowRight, None, Some(2), 0),
        (Named::ArrowRight, None, Some(0), 0),
        (Named::ArrowLeft, None, Some(2), 0),
        (Named::ArrowDown, Some(2), None, 1),
        (Named::Escape, None, Some(2), 0),
        (Named::Enter, Some(2), None, 1),
        (Named::Escape, None, Some(2), 0),
        (Named::Space, Some(2), None, 1),
        (Named::Escape, None, Some(2), 0),
        (Named::Tab, None, None, 0),
        (Named::ArrowDown, None, None, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let what = format!("step {step}, {key:?}");
        assert_eq!(key_at(&mut window, key, off), 0, "{what}");
        assert_eq!(open_title(&window)?, title, "{what}: the open title");
        assert_eq!(open(&mut window).len(), menus, "{what}: the menus");
        let (shown, focused) = bar_kept(&window)?;
        assert_eq!(focused, at_title, "{what}: the focused title");
        assert_eq!(shown, menus > 0, "{what}: the row's ring");
    }
    Ok(())
}

/// The pointer (E54, W-76): the row under it lights and the focus stays on
/// the first; a row runs at the release of a press that began on it, which
/// leaving the row drops, a release beside the menu and one on another row
/// running nothing and the menu staying; a click opens a submenu, its first
/// row focused. KDE's menu runs the row under the release.
#[test]
fn a_row_runs_at_the_release_of_its_own_press() -> TestResult {
    let r = ruled();
    for in_bar in [true, false] {
        let mut window = if in_bar {
            let element = bar(&r, vec![(title("File"), rows(&r))])?;
            let mut window = Window::new(framed(element, None), SIZE)?;
            let file = titles(&window).first().ok_or("no File")?.center();
            let _ = click(&mut window, file);
            window
        } else {
            let mut window = context_window_of(&r, rows(&r))?;
            right_click(&mut window, Point::new(100.0, 80.0));
            window
        };
        let away = Point::new(480.0, 390.0);
        let _ = shot(&mut window, at(away));
        let laid = |window: &mut Window<'_>| -> Vec<Vec<Rectangle>> {
            if in_bar {
                open(window).into_iter().map(|menu| menu.rows).collect()
            } else {
                (context_menus(window).into_iter())
                    .map(|(_, rows)| rows)
                    .collect()
            }
        };
        let menus = laid(&mut window);
        let top = menus.first().ok_or("no menu")?;
        let centre = |row: usize| top.get(row).map(|row| row.center()).ok_or("no row");
        let (new, recent, close) = (centre(0)?, centre(1)?, centre(4)?);
        let led = |window: &Window<'_>| {
            if in_bar {
                current(window)
            } else {
                context_led(window)
            }
        };
        for (to, what) in [(away, "beside the menu"), (close, "on another row")] {
            hover(&mut window, new);
            let _ = shot(&mut window, at(new));
            press_at(&mut window, new);
            hover(&mut window, to);
            let _ = shot(&mut window, at(to));
            let up = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
            let (_, told) = send_told(&mut window, up, at(to));
            let _ = shot(&mut window, at(to));
            let what = format!("in a bar {in_bar}: let go {what}");
            assert_eq!((told, laid(&mut window).len()), (0, 1), "{what}");
            assert_eq!(led(&window)?, (Vec::new(), Some(0)), "{what}: the focus");
        }
        let _ = click(&mut window, recent);
        hover(&mut window, recent);
        let _ = shot(&mut window, at(recent));
        hover(&mut window, recent);
        assert_eq!(led(&window)?, (vec![1], Some(0)), "in a bar {in_bar}");
        let _ = key_at(&mut window, Named::Escape, recent);
        assert_eq!(click(&mut window, close), 1, "in a bar {in_bar}: a click");
        assert_eq!(laid(&mut window).len(), 0, "in a bar {in_bar}: closed");
    }
    Ok(())
}

/// Shift+F10's press and the Menu key's release open the context menu over
/// WinUI's list (E44) with the first row focused and shown so (E53), and
/// the list behind it gets no key meanwhile.
#[test]
fn the_menu_keys_open_a_context_menu_over_winuis_list() -> TestResult {
    let mut r = ruled();
    r.list.interaction = Some(ListInteraction::WinUiListView);
    let place = Point::new(100.0, 80.0);
    for (event, what) in [
        (
            crate::widgets::drop_down::tests::held_key(
                keyboard::Key::Named(Named::F10),
                None,
                false,
                Modifiers::SHIFT,
            ),
            "Shift+F10",
        ),
        (release(Named::ContextMenu), "the Menu key let go"),
    ] {
        let (mut window, chosen) = context_over_list(&r, 12)?;
        window.focus(LIST);
        let _ = key_at(&mut window, Named::ArrowDown, place);
        assert_eq!(chosen.take().len(), 1, "{what}: the list has the keys");
        let _ = typed_at(&mut window, event, place);
        assert!(context_open(&mut window).is_some(), "{what}: opens");
        assert_eq!(context_led(&window)?, (Vec::new(), Some(0)), "{what}");
        let _ = key_at(&mut window, Named::PageDown, place);
        assert_eq!(*chosen.borrow(), [0_usize; 0], "{what}: the list's");
        assert!(context_open(&mut window).is_some(), "{what}: open");
    }
    Ok(())
}
