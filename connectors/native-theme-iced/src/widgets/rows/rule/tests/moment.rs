//! When a pressed row is chosen where the theme states it:
//! `list.selects_at_press` and `sidebar.selects_at_press` (macos-rows.md
//! MAC-57.22).

use native_theme::{Preset, Theme, ThemeContext};

use super::*;
use crate::widgets::list::tests::{px, shot_at};

const QT_LIST: View = View::List(Some(ListInteraction::QtItemView));
const QT_BAR: View = View::SideBar(Some(SidebarInteraction::KPageView));

/// `view`'s theme with the moment `stated`.
fn stating(view: View, stated: Option<bool>) -> ResolvedTheme {
    let mut r = view.theme();
    r.list.selects_at_press = stated;
    r.sidebar.selects_at_press = stated;
    r
}

/// What a press on row 2 chooses in `view` under `r`, and what its release
/// over row `release` chooses after it.
fn chosen(
    view: View,
    r: &ResolvedTheme,
    release: usize,
) -> Result<[Vec<usize>; 2], Box<dyn std::error::Error>> {
    let (mut window, log) = view.window(r, SIZE)?;
    let (_, rows) = boxes(&window).ok_or("no rows")?;
    let _ = press_at(&mut window, rows[2].center(), LEFT);
    let pressed = log.take();
    let _ = release_at(&mut window, rows[release].center(), LEFT);
    Ok([pressed, log.take()])
}

/// Stated, the field decides under every interaction: `false` chooses at the
/// release on the row pressed and nothing beside it, `true` at the press.
/// Read from the interaction alone, `false` would change nothing under Qt's
/// and AppKit's and `true` nothing under GTK's and WinUI's.
#[test]
fn the_stated_moment_beats_the_interactions() -> TestResult {
    let (at_press, at_release) = ([vec![2], vec![]], [vec![], vec![2]]);
    for (view, unstated) in [
        (NS_LIST, &at_press),
        (NS_BAR, &at_press),
        (QT_LIST, &at_press),
        (QT_BAR, &at_press),
        (GTK_LIST, &at_release),
        (GTK_BAR, &at_release),
        (WIN_LIST, &at_release),
        (WIN_BAR, &at_release),
    ] {
        for (stated, want) in [
            (None, unstated),
            (Some(true), &at_press),
            (Some(false), &at_release),
        ] {
            let what = format!("{view:?}, {stated:?}");
            let r = stating(view, stated);
            assert_eq!(chosen(view, &r, 2)?, *want, "{what}");
            let beside = [want[0].clone(), vec![]];
            assert_eq!(chosen(view, &r, 0)?, beside, "{what}: let go beside it");
        }
    }
    Ok(())
}

/// With `false` the press gives the focus as `list.takes_focus_at_press`
/// says, makes no row current, and leaves the row held drawn as at rest, the
/// pixel beside its text; unstated, the row held has its pressed look.
#[test]
fn a_row_held_is_at_rest_and_the_press_gives_the_focus() -> TestResult {
    for (stated, focuses) in [(None, true), (Some(false), false)] {
        let mut r = stating(NS_LIST, Some(false));
        r.list.takes_focus_at_press = stated;
        let (mut window, _) = NS_LIST.window(&r, SIZE)?;
        let (_, rows) = boxes(&window).ok_or("no rows")?;
        let _ = press_at(&mut window, rows[2].center(), LEFT);
        assert_eq!(window.holds_focus(), focuses, "{stated:?}");
        assert_ne!(current(&window), Some(2), "{stated:?}");
    }
    for view in [NS_LIST, NS_BAR] {
        for (stated, at_rest) in [(None, false), (Some(false), true)] {
            let (mut window, _) = view.window(&stating(view, stated), SIZE)?;
            let (_, rows) = boxes(&window).ok_or("no rows")?;
            let two = rows[2].center();
            let (x, y) = (rows[2].x + rows[2].width - 24.0, two.y);
            let before = shot_at(&mut window, mouse::Cursor::Unavailable);
            let rest = px(&window, &before, x, y).ok_or("no pixel")?;
            let _ = press_at(&mut window, two, LEFT);
            let now = Instant::now();
            let over = mouse::Cursor::Available(two);
            let _ = window.frame(now, over);
            let _ = window.frame(now + Duration::from_secs(1), over);
            let held = shot_at(&mut window, over);
            let held = px(&window, &held, x, y).ok_or("no pixel")?;
            assert_eq!(held == rest, at_rest, "{view:?}, {stated:?}");
        }
    }
    Ok(())
}

/// Several rows under `false`: a click on one of two selected leaves both
/// until its release, which selects it alone, and one with Shift or Control
/// selects then what the interaction's press would. Under Qt's item view
/// model the release of a plain click would else wait for another.
#[test]
fn several_rows_change_at_the_release() -> TestResult {
    for view in [NS_LIST, QT_LIST] {
        for (modifiers, want) in [(Modifiers::empty(), vec![3]), (Modifiers::COMMAND, vec![1])] {
            let what = format!("{view:?}, {modifiers:?}");
            let r = stating(view, Some(false));
            let handed: Rc<RefCell<Vec<Vec<usize>>>> = Rc::default();
            let push = Rc::clone(&handed);
            let names = NAMES.map(|name| ListRow::new(iced_widget::text(name)));
            let list: El<'static> = List::new(&r, names, None, |_| ())?
                .height(Length::Fill)
                .selection([1, 3], move |rows| push.borrow_mut().push(rows))
                .into();
            let mut window = Window::new(list, SIZE)?;
            let (_, rows) = boxes(&window).ok_or("no rows")?;
            let changed = keyboard::Event::ModifiersChanged(modifiers);
            let none = mouse::Cursor::Unavailable;
            let _ = send_told(&mut window, Event::Keyboard(changed), none);
            let _ = press_at(&mut window, rows[3].center(), LEFT);
            assert!(handed.borrow().is_empty(), "{what}: the press");
            let _ = release_at(&mut window, rows[3].center(), LEFT);
            assert_eq!(*handed.borrow(), [want], "{what}: the release");
        }
    }
    Ok(())
}

/// macOS 27 chooses at the release, macOS 26 at the press, in its lists and
/// side bars.
#[test]
fn macos_27_chooses_at_the_release() -> TestResult {
    let list = View::List(None);
    let bar = View::SideBar(None);
    for (preset, want) in [
        (Preset::MacosTahoe, [vec![2], vec![]]),
        (Preset::MacosGoldenGate, [vec![], vec![2]]),
    ] {
        let r = Theme::preset(preset).resolve(&ThemeContext::light());
        for view in [list, bar] {
            assert_eq!(chosen(view, &r, 2)?, want, "{preset:?}, {view:?}");
        }
    }
    Ok(())
}
