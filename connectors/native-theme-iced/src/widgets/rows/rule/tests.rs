use std::cell::RefCell;
use std::rc::Rc;

use iced_core::layout::Layout;
use iced_core::time::{Duration, Instant};
use iced_core::{Length, Point, Size, mouse, touch};
use native_theme::ResolvedTheme;

use super::super::{ListRow, State, content};
use super::*;
use crate::widgets::drop_down::tests::{held_key, send_told};
use crate::widgets::list::tests::{press_at, release_at};
use crate::widgets::scroll::offset_of;
use crate::widgets::text_field::state_of;
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};
use crate::widgets::{List, SideBar};

const SIZE: Size = Size::new(300.0, 150.0);
const ID: &str = "rows";
const LEFT: mouse::Button = mouse::Button::Left;

/// The rows' texts.
const NAMES: [&str; 12] = [
    "alpha", "Bravo", "beta", "delta", "echo", "fox", "golf", "hotel", "india", "kilo", "lima",
    "mike",
];

type Log = Rc<RefCell<Vec<usize>>>;

/// The view a case runs in.
#[derive(Clone, Copy, Debug)]
enum View {
    List(Option<ListInteraction>),
    SideBar(Option<SidebarInteraction>),
}

impl View {
    /// kde-breeze with this view's interaction in place of its own.
    fn theme(self) -> ResolvedTheme {
        let mut r = kde();
        match self {
            Self::List(interaction) => r.list.interaction = interaction,
            Self::SideBar(interaction) => r.sidebar.interaction = interaction,
        }
        r
    }

    /// The view of `r` showing [`NAMES`] in a window of `size`, row 1
    /// chosen, each row's message logged and the application choosing none
    /// of them.
    fn window(
        self,
        r: &ResolvedTheme,
        size: Size,
    ) -> Result<(Window<'static>, Log), Box<dyn std::error::Error>> {
        let log = Log::default();
        let push = Rc::clone(&log);
        let select = move |row| push.borrow_mut().push(row);
        let rows = NAMES.map(|name| ListRow::new(iced_widget::text(name)));
        let id = widget::Id::new(ID);
        let element: El<'static> = match self {
            Self::List(_) => List::new(r, rows, Some(1), select)?
                .height(Length::Fill)
                .id(id)
                .into(),
            Self::SideBar(_) => SideBar::new(r, rows, 1, select)?
                .width(Length::Fill)
                .id(id)
                .into(),
        };
        Ok((Window::new(element, size)?, log))
    }
}

const GTK_LIST: View = View::List(Some(ListInteraction::GtkListBox));
const GTK_BAR: View = View::SideBar(Some(SidebarInteraction::GtkListBox));
const NS_LIST: View = View::List(Some(ListInteraction::NsTableView));
const NS_BAR: View = View::SideBar(Some(SidebarInteraction::NsOutlineView));
const WIN_LIST: View = View::List(Some(ListInteraction::WinUiListView));
const WIN_BAR: View = View::SideBar(Some(SidebarInteraction::WinUiNavigationView));

mod changed;
mod gtk;
mod moment;
mod winui;

/// In a case, the row PageDown from row 1 reaches: the whole rows in view
/// less one further (GN-29: 8 of 22 px in 200; GN-83.19).
const PAGE: usize = usize::MAX;

fn key(named: Named, modifiers: Modifiers) -> Event {
    held_key(keyboard::Key::Named(named), None, false, modifiers)
}

fn typed(letter: &str) -> Event {
    let key = keyboard::Key::Character(letter.into());
    held_key(key, Some(letter), false, Modifiers::empty())
}

/// The row the view holds current.
fn current(window: &Window<'_>) -> Option<usize> {
    state_of::<State>(&window.tree)?.current.row
}

/// How far the view is scrolled down.
fn scrolled(window: &Window<'_>) -> Result<f32, &'static str> {
    let area = window.tree.children.first().ok_or("no scroll area")?;
    Ok(offset_of(area).ok_or("no scroll")?.y)
}

/// The view's box and each row's, unscrolled.
fn boxes(window: &Window<'_>) -> Option<(Rectangle, Vec<Rectangle>)> {
    let panel = Layout::new(&window.node);
    let view = panel.children().next()?.children().next()?.bounds();
    let rows = content(panel)?.children().map(|row| row.bounds());
    Some((view, rows.collect()))
}

/// The row [`PAGE`] stands for.
fn page_row(window: &Window<'_>) -> Result<usize, &'static str> {
    let (view, rows) = boxes(window).ok_or("no rows")?;
    let top = rows.first().ok_or("no row")?.y;
    let whole = (rows.iter())
        .filter(|row| row.y + row.height - top <= view.height)
        .count();
    if !(2..NAMES.len() - 2).contains(&whole) {
        return Err("the view shows too few rows or all: the page proves nothing");
    }
    Ok(whole)
}

/// What each key sends, the row current after it and whether the view took
/// it, in a focused view of twelve rows whose row 1 is chosen, the
/// application choosing none of those sent: GTK's list box as GN-29 and
/// GN-89.1 to GN-89.7 read it, its side bar as GN-83.19 and GN-89.13, which
/// leaves the keys at an end to what is round it, AppKit's as F2I-3.1 to F2I-3.3; a key no
/// source reads goes on. Without the rules every key would go on, as in
/// the views of a theme that states no interaction, the last two.
#[test]
fn each_key_does_what_its_platform_has() -> TestResult {
    use Named::{
        ArrowDown, ArrowLeft, ArrowRight, ArrowUp, End, Enter, Home, PageDown, PageUp, Space, Tab,
    };
    type Case = (Vec<Event>, Vec<usize>, usize, bool);
    let plain = |named| key(named, Modifiers::empty());
    let shift = |named| key(named, Modifiers::SHIFT);
    let control = |named| key(named, Modifiers::CTRL);
    let both = |named| key(named, Modifiers::CTRL | Modifiers::SHIFT);
    let gtk: Vec<Case> = vec![
        (vec![plain(ArrowDown)], vec![2], 2, true),
        (vec![plain(ArrowUp)], vec![0], 0, true),
        (vec![plain(Home)], vec![0], 0, true),
        (vec![plain(End)], vec![11], 11, true),
        (vec![plain(PageDown)], vec![PAGE], PAGE, true),
        (vec![plain(PageUp)], vec![0], 0, true),
        (vec![shift(ArrowDown)], vec![2], 2, true),
        (vec![control(ArrowDown)], vec![], 2, true),
        (vec![control(ArrowUp)], vec![], 0, true),
        (vec![control(ArrowDown), plain(Space)], vec![2], 2, true),
        (vec![plain(Space)], vec![], 1, true),
        (vec![plain(ArrowLeft)], vec![], 1, false),
        (vec![plain(ArrowRight)], vec![], 1, false),
        (vec![control(Home)], vec![], 0, true),
        (vec![control(End)], vec![], 11, true),
        (vec![control(PageDown)], vec![], PAGE, true),
        (vec![control(PageUp)], vec![], 0, true),
        (vec![shift(End)], vec![11], 11, true),
        (vec![plain(Home), plain(Home)], vec![0], 0, true),
        (vec![typed("d")], vec![], 1, false),
        (vec![control(ArrowDown), plain(Enter)], vec![2], 2, true),
        (vec![control(ArrowDown), control(Enter)], vec![], 2, false),
        (vec![control(ArrowDown), shift(Enter)], vec![], 2, false),
        (vec![control(ArrowDown), control(Space)], vec![2], 2, true),
        (vec![control(ArrowDown), shift(Space)], vec![], 2, false),
        (vec![control(Tab)], vec![], 1, false),
    ];
    let list: Vec<Case> = vec![
        (vec![plain(Tab)], vec![2], 2, true),
        (vec![shift(Tab)], vec![0], 0, true),
        (vec![plain(End), plain(Tab)], vec![11], 11, false),
        (vec![plain(Home), shift(Tab)], vec![0], 0, false),
        (vec![plain(End), plain(ArrowDown)], vec![11], 11, true),
        (vec![plain(End), plain(PageDown)], vec![11], 11, true),
        (vec![plain(Home), plain(ArrowUp)], vec![0], 0, true),
        (vec![both(ArrowDown)], vec![], 2, true),
        (vec![both(ArrowUp)], vec![], 0, true),
        (vec![both(End)], vec![], 11, true),
    ];
    let bar: Vec<Case> = vec![
        (vec![both(ArrowDown)], vec![], 1, false),
        (vec![plain(Tab)], vec![], 1, false),
        (vec![shift(Tab)], vec![], 1, false),
        (vec![plain(End), plain(ArrowDown)], vec![11], 11, false),
        (vec![plain(End), plain(PageDown)], vec![11], 11, false),
        (vec![plain(Home), plain(ArrowUp)], vec![0], 0, false),
        (vec![plain(Home), plain(PageUp)], vec![0], 0, false),
    ];
    let ns: Vec<Case> = vec![
        (vec![plain(ArrowDown)], vec![2], 2, true),
        (vec![plain(ArrowUp)], vec![0], 0, true),
        (vec![plain(End)], vec![], 1, true),
        (vec![typed("d")], vec![3], 3, true),
        (vec![typed("b"), typed("e")], vec![2], 2, true),
        (
            vec![typed("d"), plain(ArrowDown), typed("e")],
            vec![3, 4, 4],
            4,
            true,
        ),
        (vec![typed("z")], vec![], 1, false),
        (vec![plain(Home)], vec![], 1, false),
        (vec![plain(PageDown)], vec![], 1, false),
        (vec![plain(PageUp)], vec![], 1, false),
        (vec![control(ArrowDown)], vec![], 1, false),
        (vec![plain(Space)], vec![], 1, false),
        (vec![plain(Enter)], vec![], 1, false),
        (vec![plain(Tab)], vec![], 1, false),
    ];
    let none = mouse::Cursor::Unavailable;
    for (view, cases) in [
        (GTK_LIST, [gtk.clone(), list].concat()),
        (GTK_BAR, [gtk, bar].concat()),
        (NS_LIST, ns.clone()),
        (NS_BAR, ns),
    ] {
        let r = view.theme();
        for (events, sent, row, taken) in cases {
            let (mut window, log) = view.window(&r, SIZE)?;
            let page = page_row(&window)?;
            let paged = |row: usize| if row == PAGE { page } else { row };
            window.focus(ID);
            let mut captured = false;
            for event in &events {
                (captured, _) = send_told(&mut window, event.clone(), none);
            }
            let sent: Vec<usize> = sent.into_iter().map(paged).collect();
            assert_eq!(*log.borrow(), sent, "{view:?}: {events:?}");
            assert_eq!(current(&window), Some(paged(row)), "{view:?}: {events:?}");
            assert_eq!(captured, taken, "{view:?}: {events:?} taken");
        }
    }
    for view in [View::List(None), View::SideBar(None)] {
        let (mut window, log) = view.window(&view.theme(), SIZE)?;
        window.focus(ID);
        for event in [plain(ArrowDown), plain(End), plain(Space), typed("d")] {
            let (captured, _) = send_told(&mut window, event, none);
            assert!(!captured, "{view:?}: no interaction stated");
        }
        assert!(log.borrow().is_empty(), "{view:?}: no interaction stated");
    }
    Ok(())
}

/// Under AppKit's rules every key but a letter ends the word typed: "b",
/// the key and "e" find echo, where the view does nothing with the key too.
/// Shift, pressed for a capital, does not: beta is found, as with no key
/// between. With the word ended by the view's own keys alone each would
/// find beta.
#[test]
fn another_key_ends_appkits_word() -> TestResult {
    let (beta, echo) = (2, 4);
    let none = mouse::Cursor::Unavailable;
    let command = || {
        let key = keyboard::Key::Character("k".into());
        held_key(key, Some("k"), false, Modifiers::LOGO)
    };
    for view in [NS_LIST, NS_BAR] {
        let r = view.theme();
        for (between, want) in [
            (None, beta),
            (Some(key(Named::Shift, Modifiers::SHIFT)), beta),
            (Some(key(Named::Space, Modifiers::empty())), echo),
            (Some(key(Named::Enter, Modifiers::empty())), echo),
            (Some(key(Named::Home, Modifiers::empty())), echo),
            (Some(key(Named::PageDown, Modifiers::empty())), echo),
            (Some(key(Named::ArrowLeft, Modifiers::empty())), echo),
            (Some(command()), echo),
        ] {
            let what = format!("{view:?}: {between:?}");
            let (mut window, log) = view.window(&r, SIZE)?;
            window.focus(ID);
            let events = [Some(typed("b")), between, Some(typed("e"))];
            for event in events.into_iter().flatten() {
                let _ = send_told(&mut window, event, none);
            }
            assert_eq!(log.borrow().last(), Some(&want), "{what}");
            assert_eq!(current(&window), Some(want), "{what}");
        }
    }
    Ok(())
}

/// F2I-3.2: End scrolls AppKit's view to its end, row 1 chosen and current
/// still; a key that moved would leave the last row current.
#[test]
fn appkits_end_scrolls_alone() -> TestResult {
    for view in [NS_LIST, NS_BAR] {
        let (mut window, log) = view.window(&view.theme(), SIZE)?;
        window.focus(ID);
        let end = key(Named::End, Modifiers::empty());
        let _ = send_told(&mut window, end, mouse::Cursor::Unavailable);
        let (area, rows) = boxes(&window).ok_or("no rows")?;
        let last = rows.last().ok_or("no row")?;
        let bottom = last.y + last.height - scrolled(&window)?;
        assert!(
            bottom <= area.y + area.height + 0.5,
            "{view:?}: the last row ends at {bottom} in {area:?}"
        );
        assert!(log.borrow().is_empty(), "{view:?}");
        assert_eq!(current(&window), Some(1), "{view:?}");
    }
    Ok(())
}

/// GN-29, windows.md E40, E48: a click chooses GTK's and WinUI's row at its
/// release, over the row pressed alone, a lost finger none; AppKit's and a
/// view's with no interaction stated at the press.
#[test]
fn a_click_chooses_at_the_platforms_moment() -> TestResult {
    for (view, at_release) in [
        (GTK_LIST, true),
        (GTK_BAR, true),
        (WIN_LIST, true),
        (WIN_BAR, true),
        (NS_LIST, false),
        (View::List(None), false),
        (View::SideBar(None), false),
    ] {
        let (mut window, log) = view.window(&view.theme(), SIZE)?;
        let (_, rows) = boxes(&window).ok_or("no rows")?;
        let (two, zero) = (rows[2].center(), rows[0].center());
        let pressed = press_at(&mut window, two, LEFT);
        let released = release_at(&mut window, two, LEFT);
        let want = if at_release { (0, 1) } else { (1, 0) };
        assert_eq!(
            (pressed, released),
            want,
            "{view:?}: the press, the release"
        );
        assert_eq!(*log.borrow(), [2], "{view:?}");
        if !at_release {
            continue;
        }
        window.a_while_later();
        let _ = press_at(&mut window, zero, LEFT);
        assert_eq!(release_at(&mut window, two, LEFT), 0, "{view:?}: beside it");
        let id = touch::Finger(0);
        let position = zero;
        for event in [
            touch::Event::FingerPressed { id, position },
            touch::Event::FingerLost { id, position },
        ] {
            let cursor = mouse::Cursor::Available(zero);
            let (_, told) = send_told(&mut window, Event::Touch(event), cursor);
            assert_eq!(told, 0, "{view:?}: a lost finger");
        }
        assert_eq!(*log.borrow(), [2], "{view:?}");
    }
    Ok(())
}

/// Row 3, cut in the middle by the view's foot, clicked: GTK's view and
/// WinUI's list show it whole at once (GN-83.22, windows.md E42), its
/// navigation view, which is not read, never; AppKit's only after the wait the theme
/// gives (MAC-48.1: 443 to 662 ms; here 500), and not at all where it
/// gives none.
#[test]
fn a_part_shown_row_is_shown_whole() -> TestResult {
    for (view, extra, whole_at_once) in [
        (GTK_LIST, None, true),
        (GTK_BAR, None, true),
        (WIN_LIST, None, true),
        (WIN_BAR, None, false),
        (NS_LIST, Some(200), false),
        (NS_BAR, Some(200), false),
        (NS_LIST, None, false),
        (View::List(None), Some(200), false),
    ] {
        let mut r = view.theme();
        r.timings.double_click_ms = Some(300);
        r.timings.row_reveal_extra_ms = extra;
        let (window, _) = view.window(&r, SIZE)?;
        let (area, rows) = boxes(&window).ok_or("no rows")?;
        let cut = rows[3].center_y() - (area.y + area.height);
        let (mut window, _) = view.window(&r, Size::new(SIZE.width, SIZE.height + cut))?;
        let (area, rows) = boxes(&window).ok_or("no rows")?;
        let (row, foot) = (rows[3], area.y + area.height);
        assert!(
            row.y + 2.0 < foot && foot + 2.0 < row.y + row.height,
            "{view:?}: {row:?} is not cut at {foot}"
        );
        let point = Point::new(row.center_x(), row.y + 1.0);
        let start = Instant::now();
        let _ = window.redraw_at(start);
        let _ = press_at(&mut window, point, LEFT);
        let _ = release_at(&mut window, point, LEFT);
        let whole = |window: &Window<'_>| {
            scrolled(window).map(|scrolled| row.y + row.height - scrolled <= foot + 0.5)
        };
        assert_eq!(
            whole(&window)?,
            whole_at_once,
            "{view:?}, {extra:?}: at once"
        );
        let _ = window.redraw_at(start);
        let _ = window.redraw_at(start + Duration::from_millis(499));
        assert_eq!(
            whole(&window)?,
            whole_at_once,
            "{view:?}, {extra:?}: before"
        );
        let _ = window.redraw_at(start + Duration::from_millis(501));
        let stated = !matches!(view, View::List(None) | View::SideBar(None));
        let waited = stated && extra.is_some();
        assert_eq!(
            whole(&window)?,
            whole_at_once || waited,
            "{view:?}, {extra:?}: after the wait"
        );
    }
    Ok(())
}

/// `list.takes_focus_at_press` `false`: a press chooses its row and the
/// list takes no focus; `true` and unstated: it takes it.
#[test]
fn a_press_gives_the_focus_as_the_list_states() -> TestResult {
    for (stated, focuses) in [(None, true), (Some(true), true), (Some(false), false)] {
        let mut r = NS_LIST.theme();
        r.list.takes_focus_at_press = stated;
        let (mut window, log) = NS_LIST.window(&r, SIZE)?;
        let (_, rows) = boxes(&window).ok_or("no rows")?;
        let _ = press_at(&mut window, rows[2].center(), LEFT);
        assert_eq!(*log.borrow(), [2], "{stated:?}: chosen");
        assert_eq!(window.holds_focus(), focuses, "{stated:?}");
    }
    Ok(())
}

/// Several rows (F2I-3.4): after a click on row 1 a click on row 3 selects
/// rows 1 to 3 with Shift and rows 1 and 3 with Command (Control off
/// macOS).
#[test]
fn appkits_clicks_with_modifiers_select_several_rows() -> TestResult {
    for (view, held, want) in [
        (NS_LIST, Modifiers::SHIFT, vec![1, 2, 3]),
        (NS_LIST, Modifiers::COMMAND, vec![1, 3]),
    ] {
        let r = view.theme();
        let handed: Rc<RefCell<Vec<Vec<usize>>>> = Rc::default();
        let list = |rows: Vec<usize>| -> Result<El<'static>, crate::Unmapped> {
            let push = Rc::clone(&handed);
            let names = NAMES.map(|name| ListRow::new(iced_widget::text(name)));
            Ok(List::new(&r, names, None, |_| ())?
                .height(Length::Fill)
                .selection(rows, move |rows| push.borrow_mut().push(rows))
                .into())
        };
        let mut window = Window::new(list(Vec::new())?, SIZE)?;
        let (_, rows) = boxes(&window).ok_or("no rows")?;
        let click = |window: &mut Window<'_>, row: usize| {
            let _ = press_at(window, rows[row].center(), LEFT);
            let _ = release_at(window, rows[row].center(), LEFT);
        };
        click(&mut window, 1);
        assert_eq!(handed.borrow().last(), Some(&vec![1]), "{view:?}");
        window.rebuild(list(vec![1])?);
        window.a_while_later();
        let changed = Event::Keyboard(keyboard::Event::ModifiersChanged(held));
        let _ = send_told(&mut window, changed, mouse::Cursor::Unavailable);
        click(&mut window, 3);
        assert_eq!(handed.borrow().last(), Some(&want), "{view:?}, {held:?}");
    }
    Ok(())
}
