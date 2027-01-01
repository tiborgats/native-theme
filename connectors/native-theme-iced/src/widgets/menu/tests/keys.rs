//! The keys of GTK's and AppKit's menus (`menu.interaction`
//! `GtkPopoverMenu`, `NsMenu`), and the delay of a mnemonic's line.

use iced_core::keyboard::Modifiers;
use iced_core::keyboard::key::Named;
use iced_core::time::{Duration, Instant};
use native_theme::{MenuInteraction, MnemonicUnderline};

use super::*;
use crate::widgets::drop_down::tests::{held_key, key_event};

const GTK: MenuInteraction = MenuInteraction::GtkPopoverMenu;
const NS: MenuInteraction = MenuInteraction::NsMenu;

/// kde-breeze with the menus' model `rule` and no mnemonics.
fn ruled(rule: MenuInteraction) -> ResolvedTheme {
    let mut r = in_mode(kde(), Some(MnemonicUnderline::NoMnemonics));
    r.menu.interaction = Some(rule);
    r
}

/// What a case presses.
#[derive(Clone, Copy, Debug)]
enum Key {
    Named(Named),
    Held(Named, Modifiers),
    Typed(&'static str),
    /// Ctrl and a letter.
    Shortcut,
}

impl Key {
    fn event(self) -> Event {
        match self {
            Self::Named(named) => key_event(keyboard::Key::Named(named), None, false),
            Self::Held(named, held) => held_key(keyboard::Key::Named(named), None, false, held),
            Self::Typed(typed) => letter(typed, Modifiers::empty()),
            Self::Shortcut => letter("s", Modifiers::CTRL),
        }
    }
}

/// What a key leaves: each open submenu's row and the current row of the
/// deepest menu; the menu closed with this many messages published; or the
/// key gone on to the window, nothing changed.
#[derive(Clone, Debug, PartialEq)]
enum Left {
    At(Vec<usize>, Option<usize>),
    Closed(usize),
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

/// Each key in turn in one open menu, and what it leaves. GTK: GN-89.15 to
/// GN-89.17, but Left, which closes its submenu alone; AppKit: F2I-11.1 to
/// F2I-11.4, MENUS-4.7, its Enter and Up not measured and the connector's own
/// choice; every other key no row reads does nothing, the open menu having
/// the keyboard (GN-27, GN-84.8), but a shortcut of the application, which
/// goes on.
fn cases(rule: MenuInteraction) -> Vec<(Key, Left)> {
    use self::Left::{At, Closed, GoesOn};
    use Key::{Held, Named as N, Shortcut, Typed};
    let top = |row: usize| At(Vec::new(), Some(row));
    if rule == GTK {
        vec![
            (N(Named::ArrowDown), top(1)),
            (N(Named::ArrowDown), top(4)),
            (N(Named::ArrowDown), top(0)),
            (N(Named::ArrowUp), top(4)),
            (N(Named::ArrowUp), top(1)),
            (N(Named::End), top(1)),
            (N(Named::Home), top(1)),
            (Typed("n"), top(1)),
            (N(Named::PageDown), top(1)),
            (N(Named::PageUp), top(1)),
            (Held(Named::ArrowDown, Modifiers::CTRL), top(4)),
            (Held(Named::ArrowUp, Modifiers::CTRL), top(1)),
            (Held(Named::ArrowDown, Modifiers::SHIFT), top(1)),
            (N(Named::Tab), top(4)),
            (Held(Named::Tab, Modifiers::SHIFT), top(1)),
            (N(Named::F10), top(1)),
            (Shortcut, GoesOn),
            (N(Named::ArrowRight), At(vec![1], Some(0))),
            (N(Named::ArrowDown), At(vec![1], Some(1))),
            (N(Named::ArrowDown), At(vec![1], Some(0))),
            (N(Named::ArrowLeft), top(1)),
            (N(Named::Space), At(vec![1], Some(0))),
            (N(Named::ArrowLeft), top(1)),
            (N(Named::Enter), At(vec![1], Some(0))),
            (N(Named::Enter), Closed(1)),
        ]
    } else {
        vec![
            (N(Named::ArrowDown), top(0)),
            (N(Named::ArrowDown), top(1)),
            (N(Named::ArrowDown), top(4)),
            (N(Named::ArrowDown), top(4)),
            (Typed("n"), top(0)),
            (Typed("d"), top(0)),
            (Typed("R"), top(1)),
            (N(Named::Home), top(1)),
            (N(Named::End), top(1)),
            (Shortcut, GoesOn),
            (N(Named::ArrowRight), At(vec![1], None)),
            (N(Named::ArrowDown), At(vec![1], Some(0))),
            (Typed("t"), At(vec![1], Some(1))),
            (N(Named::ArrowLeft), top(1)),
            (N(Named::ArrowUp), top(0)),
            (N(Named::Escape), Closed(0)),
        ]
    }
}

/// The open menus' rows the keys lead in the context menu of `window`.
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

/// Every key of [`cases`], in a bar's menu opened by a click and in a
/// context menu: GTK's first row current as it opens, none of AppKit's.
/// Without the rules every key goes on and nothing is current.
#[test]
fn an_open_menu_takes_the_stated_models_keys() -> TestResult {
    for rule in [GTK, NS] {
        let r = ruled(rule);
        let opening = (Vec::new(), (rule == GTK).then_some(0));
        let element = bar(&r, vec![(title("File"), rows(&r))]).map_err(|e| format!("{e:?}"))?;
        let mut window = Window::new(framed(element, None), SIZE)?;
        let file = titles(&window).first().ok_or("no File")?.center();
        let _ = click(&mut window, file);
        let _ = shot(&mut window, at(file));
        assert_eq!(current(&window)?, opening, "{rule:?}: a bar's menu opens");
        let mut was = opening.clone();
        for (key, left) in cases(rule) {
            let what = format!("{rule:?}, a bar's menu, {key:?}");
            let (captured, told) = send_told(&mut window, key.event(), at(file));
            let _ = shot(&mut window, at(file));
            let menus = open(&mut window).len();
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
                Left::GoesOn => assert_eq!((captured, told), (false, 0), "{what}"),
            }
            assert_eq!(current(&window)?, was, "{what}");
        }

        let mut window = context_window_of(&r, rows(&r))?;
        let place = Point::new(100.0, 80.0);
        right_click(&mut window, place);
        let _ = shot(&mut window, at(place));
        assert_eq!(context_led(&window)?, opening, "{rule:?}: a context menu");
        // Away from the rows, which the pointer at rest over one would make
        // current where the keys have made none.
        let place = Point::new(400.0, 300.0);
        hover(&mut window, place);
        let mut was = opening;
        for (key, left) in cases(rule) {
            let what = format!("{rule:?}, a context menu, {key:?}");
            let (captured, told) = send_told(&mut window, key.event(), at(place));
            let _ = shot(&mut window, at(place));
            let menus = context_menus(&mut window).len();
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
                Left::GoesOn => assert_eq!((captured, told), (false, 0), "{what}"),
            }
            assert_eq!(context_led(&window)?, was, "{what}");
        }
    }
    Ok(())
}

/// The keys of a focused list do not reach it while a context menu is open
/// over it: each moved or chose a row behind the menu where a key no row
/// reads went on.
#[test]
fn an_open_menu_keeps_the_keys_from_the_list_behind_it() -> TestResult {
    use native_theme::ListInteraction;
    let lists = [
        (GTK, ListInteraction::GtkListBox),
        (NS, ListInteraction::NsTableView),
    ];
    for (rule, list) in lists {
        let mut r = ruled(rule);
        r.list.interaction = Some(list);
        let (mut window, chosen) = context_over_list(&r, 12)?;
        let place = Point::new(100.0, 80.0);
        window.focus(LIST);
        // The list has the keys: Down chooses in it.
        let _ = key_at(&mut window, Named::ArrowDown, place);
        assert_eq!(chosen.take().len(), 1, "{rule:?}: the list's Down");
        right_click(&mut window, place);
        let _ = shot(&mut window, at(place));
        assert!(window.holds_focus(), "{rule:?}: the list's focus");
        // GTK's Space runs a row.
        let harmless = if rule == GTK {
            Named::Home
        } else {
            Named::Space
        };
        for key in [
            Key::Named(Named::PageDown),
            Key::Named(Named::End),
            Key::Named(harmless),
            Key::Held(Named::ArrowDown, Modifiers::SHIFT),
            Key::Held(Named::ArrowDown, Modifiers::CTRL),
            Key::Typed("r"),
        ] {
            let what = format!("{rule:?}, {key:?}");
            let (captured, _) = send_told(&mut window, key.event(), at(place));
            assert!(captured, "{what}: the menu's");
            assert_eq!(*chosen.borrow(), [0_usize; 0], "{what}: the list's");
            assert!(context_open(&mut window).is_some(), "{what}: open");
        }
    }
    Ok(())
}

/// GTK's first row, current as the menu opens (GN-27), stays so while the
/// pointer moves over the title it was opened from, so that Down goes to
/// the second; over a row the pointer leads. Were every move of it to lead,
/// Down would go to the first.
#[test]
fn gtks_first_row_stays_current_until_the_pointer_is_on_a_row() -> TestResult {
    let r = ruled(GTK);
    let element = bar(&r, vec![(title("File"), rows(&r))])?;
    let mut window = Window::new(framed(element, None), SIZE)?;
    let file = titles(&window).first().ok_or("no File")?.center();
    let _ = click(&mut window, file);
    let _ = shot(&mut window, at(file));
    hover(&mut window, Point::new(file.x + 1.0, file.y));
    assert_eq!(current(&window)?, (Vec::new(), Some(0)), "over the title");
    let _ = key_at(&mut window, Named::ArrowDown, file);
    assert_eq!(current(&window)?, (Vec::new(), Some(1)), "Down");
    let menus = open(&mut window);
    let last = menus.first().and_then(|menu| menu.rows.last());
    let close = last.ok_or("no Close")?.center();
    hover(&mut window, close);
    let _ = shot(&mut window, at(close));
    let _ = key_at(&mut window, Named::ArrowUp, close);
    assert_eq!(current(&window)?, (Vec::new(), Some(1)), "up from Close");
    Ok(())
}

/// Right to left Left opens a submenu and Right closes it under AppKit's
/// model: the connector's choice, as KDE's menus have it, AppKit not read
/// right to left. Under GTK's Right still opens it (GN-89.18).
#[test]
fn right_to_left_the_submenus_arrows_trade_places_but_gtks() -> TestResult {
    for rule in [GTK, NS] {
        let mut r = ruled(rule);
        r.context.direction = native_theme::Direction::Rtl;
        let mut window = context_window_of(&r, rows(&r))?;
        right_click(&mut window, Point::new(300.0, 80.0));
        let away = Point::new(20.0, 380.0);
        hover(&mut window, away);
        let _ = shot(&mut window, at(away));
        let downs = if rule == GTK { 1 } else { 2 };
        for _ in 0..downs {
            let _ = key_at(&mut window, Named::ArrowDown, away);
        }
        let recent = (Vec::new(), Some(1));
        assert_eq!(context_led(&window)?, recent, "{rule:?}: precondition");
        let (into, out) = if rule == GTK {
            (Named::ArrowRight, Named::ArrowLeft)
        } else {
            (Named::ArrowLeft, Named::ArrowRight)
        };
        let _ = key_at(&mut window, out, away);
        assert_eq!(
            context_led(&window)?,
            recent,
            "{rule:?}: {out:?} opens none"
        );
        let _ = key_at(&mut window, into, away);
        assert_eq!(context_led(&window)?.0, [1], "{rule:?}: {into:?} opens it");
        let _ = key_at(&mut window, out, away);
        assert_eq!(context_led(&window)?, recent, "{rule:?}: {out:?} closes it");
    }
    Ok(())
}

/// Escape in a submenu closes the whole menu and publishes nothing, where
/// KDE's closes the submenu alone: the connector's choice, as GTK's and
/// AppKit's Escape was read with no submenu open alone (GN-27, F2I-11.4).
#[test]
fn escape_in_a_submenu_closes_the_whole_menu() -> TestResult {
    for rule in [GTK, NS] {
        let r = ruled(rule);
        let element = bar(&r, vec![(title("File"), rows(&r))])?;
        let mut window = Window::new(framed(element, None), SIZE)?;
        let file = titles(&window).first().ok_or("no File")?.center();
        let _ = click(&mut window, file);
        let _ = shot(&mut window, at(file));
        let steps = if rule == GTK { 1 } else { 2 };
        for _ in 0..steps {
            let _ = key_at(&mut window, Named::ArrowDown, file);
        }
        let _ = key_at(&mut window, Named::ArrowRight, file);
        assert_eq!(open(&mut window).len(), 2, "{rule:?}: a submenu open");
        assert_eq!(key_at(&mut window, Named::Escape, file), 0, "{rule:?}");
        assert_eq!(open(&mut window).len(), 0, "{rule:?}: closed");
    }
    Ok(())
}

/// A bar's title takes Alt and its letter under GTK's model where the theme
/// has mnemonics, as under KDE's, and neither takes it under the mode
/// `NoMnemonics`, whose line shows with Alt held no more than at rest.
#[test]
fn a_titles_letter_follows_the_mnemonic_mode() -> TestResult {
    let off = Point::new(300.0, 300.0);
    for rule in [MenuInteraction::QMenu, GTK] {
        for (mode, opens) in [
            (MnemonicUnderline::WhileAltHeld, Some(0)),
            (MnemonicUnderline::NoMnemonics, None),
        ] {
            let mut r = in_mode(kde(), Some(mode));
            r.menu.interaction = Some(rule);
            let (mut window, _) = s1_bar(&r)?;
            let rest = shot(&mut window, mouse::Cursor::Unavailable);
            let held = Event::Keyboard(keyboard::Event::ModifiersChanged(Modifiers::ALT));
            let _ = send(&mut window, held, at(off));
            let now = shot(&mut window, mouse::Cursor::Unavailable);
            assert_eq!(now != rest, opens.is_some(), "{rule:?}, {mode:?}: the line");
            let _ = typed_at(&mut window, letter("f", Modifiers::ALT), off);
            assert_eq!(open_title(&window)?, opens, "{rule:?}, {mode:?}: Alt+F");
        }
    }
    Ok(())
}

/// GN-84.14: with `typography.mnemonic_delay_ms` 300 a title's line shows
/// 300 ms after Alt went down, in an enabled and a disabled bar, and goes
/// with Alt; without the delay stated it shows at once. Were the delay not
/// read, the frame just before it would show the line.
#[test]
fn a_titles_line_waits_the_stated_delay() -> TestResult {
    let mut r = in_mode(kde(), Some(MnemonicUnderline::WhileAltHeld));
    r.typography.mnemonic_delay_ms = Some(300);
    for enabled in [true, false] {
        let element: Mapped<El<'static>> = if enabled {
            mnemonic_bar(
                &r,
                vec![(
                    "&File",
                    vec![Entry::new(&r, "New").on_press_maybe(Some(()))],
                )],
            )
        } else {
            mnemonic_bar_disabled(&r, vec!["&File"])
        };
        let mut window = Window::new(framed(element?, None), SIZE)?;
        let none = mouse::Cursor::Unavailable;
        let alt = |held| Event::Keyboard(keyboard::Event::ModifiersChanged(held));
        let frame = |now: Instant| Event::Window(window::Event::RedrawRequested(now));
        let _ = send(&mut window, frame(Instant::now()), none);
        let rest = shot(&mut window, none);
        let before = Instant::now();
        let _ = send(&mut window, alt(Modifiers::ALT), none);
        let after = Instant::now();
        assert!(shot(&mut window, none) == rest, "{enabled}: at the press");
        let _ = send(
            &mut window,
            frame(before + Duration::from_millis(299)),
            none,
        );
        assert!(
            shot(&mut window, none) == rest,
            "{enabled}: before its time"
        );
        let _ = send(&mut window, frame(after + Duration::from_millis(300)), none);
        assert!(shot(&mut window, none) != rest, "{enabled}: at its time");
        let _ = send(&mut window, alt(Modifiers::empty()), none);
        assert!(shot(&mut window, none) == rest, "{enabled}: gone with Alt");
    }
    Ok(())
}
