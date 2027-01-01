//! The presses of GTK's menus, their current row off the pointer, and the
//! titles of their bar (`menu.interaction` `GtkPopoverMenu`, gnome-rows.md
//! GN-89.15 to GN-89.24); the keys both menus share are the keys' tests'.

use iced_core::keyboard::Modifiers;
use iced_core::keyboard::key::Named;
use iced_core::mouse::Button as Pressed;
use native_theme::{Direction, MenuInteraction, MnemonicUnderline};

use super::*;
use crate::widgets::drop_down::tests::{held_key, key_event};

/// The pointer where it is on no menu.
const AWAY: Point = Point::new(480.0, 390.0);

/// kde-breeze with the menus' model `rule` and no mnemonics.
fn ruled(rule: MenuInteraction) -> ResolvedTheme {
    let mut r = in_mode(kde(), Some(MnemonicUnderline::NoMnemonics));
    r.menu.interaction = Some(rule);
    r
}

fn gtk() -> ResolvedTheme {
    ruled(MenuInteraction::GtkPopoverMenu)
}

/// New, Recent (One, Two), a separator, a disabled row and Close.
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

/// The bar of File ([`rows`]), Empty without entries and View (Zoom).
fn bar_window(r: &ResolvedTheme) -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let view = vec![Entry::new(r, "Zoom").on_press_maybe(Some(()))];
    let menus = vec![
        (title("File"), rows(r)),
        (title("Empty"), Vec::new()),
        (title("View"), view),
    ];
    Ok(Window::new(framed(bar(r, menus)?, None), SIZE)?)
}

/// A File menu in a bar, or a context menu, of [`rows`], opened by the
/// pointer, which then is away: the window and the rows' middles.
fn opened(
    r: &ResolvedTheme,
    in_bar: bool,
) -> Result<(Window<'static>, [Point; 5]), Box<dyn std::error::Error>> {
    let mut window = if in_bar {
        let mut window = bar_window(r)?;
        let file = titles(&window).first().ok_or("no File")?.center();
        let _ = click(&mut window, file);
        window
    } else {
        let mut window = context_window_of(r, rows(r))?;
        right_click(&mut window, Point::new(100.0, 80.0));
        window
    };
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    hover(&mut window, AWAY);
    let _ = shot(&mut window, at(AWAY));
    let rows = if in_bar {
        open(&mut window).into_iter().next().map(|menu| menu.rows)
    } else {
        context_open(&mut window).map(|(_, rows)| rows)
    };
    match rows.as_deref() {
        Some([a, b, c, d, e]) => Ok((window, [a, b, c, d, e].map(Rectangle::center))),
        _ => Err("not five rows".into()),
    }
}

/// How many menus are open.
fn count(window: &mut Window<'_>, in_bar: bool) -> usize {
    if in_bar {
        open(window).len()
    } else {
        context_menus(window).len()
    }
}

/// The current row of the deepest open menu as the keys lead it.
fn row(window: &Window<'_>, in_bar: bool) -> Result<Option<usize>, &'static str> {
    fn find(tree: &Tree) -> Option<Option<usize>> {
        if tree.tag == tree::Tag::of::<ContextWait>() {
            return Some(tree.state.downcast_ref::<ContextWait>().keyed.flatten());
        }
        tree.children.iter().find_map(find)
    }
    if in_bar {
        return current(window).map(|(_, row)| row);
    }
    find(&window.tree).ok_or("no context menu")
}

/// The bar's title that has the focus with no menu open.
fn focused_title(window: &Window<'_>) -> Result<Option<usize>, &'static str> {
    fn find(tree: &Tree) -> Option<Option<usize>> {
        if tree.tag == tree::Tag::of::<Wait>() {
            return Some(tree.state.downcast_ref::<Wait>().at);
        }
        tree.children.iter().find_map(find)
    }
    find(&window.tree).ok_or("no bar")
}

/// The pointer at `point`, a frame drawn there.
fn go(window: &mut Window<'_>, point: Point) {
    hover(window, point);
    let _ = shot(window, at(point));
}

fn down(window: &mut Window<'_>, button: Pressed, point: Point) -> usize {
    let event = Event::Mouse(mouse::Event::ButtonPressed(button));
    send_told(window, event, at(point)).1
}

fn up(window: &mut Window<'_>, button: Pressed, point: Point) -> usize {
    let event = Event::Mouse(mouse::Event::ButtonReleased(button));
    send_told(window, event, at(point)).1
}

/// GN-89.20: a row runs at the release of each button, after the pointer
/// left it and came back too; let go on another row, or beside the menu, or
/// pressed on a disabled one, nothing runs and the menu stays. `iced_aw`
/// runs a row at the left button's release alone and closes its context menu
/// at every one.
#[test]
fn a_row_runs_at_the_release_of_any_button_pressed_on_it() -> TestResult {
    for in_bar in [true, false] {
        for button in [Pressed::Left, Pressed::Middle, Pressed::Right] {
            let what = format!("in a bar {in_bar}, {button:?}");
            let (mut window, [new, _, _, disabled, close]) = opened(&gtk(), in_bar)?;
            for (from, to) in [(new, close), (new, AWAY), (disabled, close)] {
                go(&mut window, from);
                assert_eq!(down(&mut window, button, from), 0, "{what}: pressed");
                go(&mut window, to);
                assert_eq!(up(&mut window, button, to), 0, "{what}: {from:?} to {to:?}");
                assert_eq!(count(&mut window, in_bar), 1, "{what}: {from:?} to {to:?}");
            }
            go(&mut window, new);
            let _ = down(&mut window, button, new);
            go(&mut window, AWAY);
            go(&mut window, new);
            assert_eq!(up(&mut window, button, new), 1, "{what}: off and back");
            assert_eq!(count(&mut window, in_bar), 0, "{what}: closed");
        }
    }
    Ok(())
}

/// GN-89.20, GN-89.21: the menu stays open with the pointer away, and a
/// press there, of the left or the right button, closes it at the press.
/// `iced_aw` closes a bar's menus as the pointer goes from them.
#[test]
fn a_press_outside_closes_the_menu_and_the_pointer_away_does_not() -> TestResult {
    for in_bar in [true, false] {
        for button in [Pressed::Left, Pressed::Right] {
            let what = format!("in a bar {in_bar}, {button:?}");
            let (mut window, _) = opened(&gtk(), in_bar)?;
            assert_eq!(count(&mut window, in_bar), 1, "{what}: the pointer away");
            assert_eq!(down(&mut window, button, AWAY), 0, "{what}");
            assert_eq!(count(&mut window, in_bar), 0, "{what}: at the press");
        }
    }
    Ok(())
}

/// GN-89.19: with the pointer off the menu, or on a disabled row, no row is
/// lit and the one it was on last stays current: the keys go on from there,
/// and Return runs it. Were it lost with the pointer, Up would go to the last
/// row, and Return do nothing.
#[test]
fn the_row_the_pointer_left_stays_current() -> TestResult {
    for in_bar in [true, false] {
        let what = format!("in a bar {in_bar}");
        let r = gtk();
        let (mut window, [_, recent, _, disabled, close]) = opened(&r, in_bar)?;
        for off in [AWAY, disabled] {
            go(&mut window, close);
            let lit = shot(&mut window, at(close));
            go(&mut window, off);
            assert!(shot(&mut window, at(off)) != lit, "{what}: still lit");
            let _ = key_at(&mut window, Named::ArrowUp, off);
            assert_eq!(row(&window, in_bar)?, Some(1), "{what}: {off:?}, Up");
            go(&mut window, close);
            go(&mut window, off);
            let _ = key_at(&mut window, Named::ArrowDown, off);
            assert_eq!(row(&window, in_bar)?, Some(0), "{what}: {off:?}, Down");
        }
        // In a submenu a click opened, its first row.
        let _ = click(&mut window, recent);
        go(&mut window, recent);
        assert_eq!(count(&mut window, in_bar), 2, "{what}: the submenu");
        let _ = key_at(&mut window, Named::ArrowDown, recent);
        assert_eq!(row(&window, in_bar)?, Some(1), "{what}: in the submenu");

        let (mut window, [.., close]) = opened(&r, in_bar)?;
        go(&mut window, close);
        go(&mut window, AWAY);
        assert_eq!(key_at(&mut window, Named::Enter, AWAY), 1, "{what}: Return");
    }
    Ok(())
}

/// The row the pointer left stays current in a view made anew, and not where
/// another row took its place: Return then runs nothing.
#[test]
fn a_row_in_the_place_of_the_left_one_is_not_current() -> TestResult {
    for (last, ran) in [("Close", 1), ("Quit", 0)] {
        let r = gtk();
        let (mut window, [.., close]) = opened(&r, false)?;
        go(&mut window, close);
        go(&mut window, AWAY);
        let mut anew = rows(&r);
        let _ = anew.pop();
        anew.push(Entry::new(&r, last).on_press_maybe(Some(())));
        window.rebuild(context_element(&r, anew)?);
        let _ = shot(&mut window, at(AWAY));
        assert_eq!(key_at(&mut window, Named::Enter, AWAY), ran, "{last}");
    }
    Ok(())
}

/// GN-89.19: an open submenu stays with the pointer off the menus, where the
/// theme states how soon one closes too, and closes that long after the
/// pointer went to another row. KDE's closes off the menus as well.
#[test]
fn a_submenu_stays_with_the_pointer_off_the_menus() -> TestResult {
    use crate::widgets::menu::tests::lit::menus;
    for (rule, stay) in [
        (MenuInteraction::GtkPopoverMenu, 2),
        (MenuInteraction::QMenu, 1),
    ] {
        for in_bar in [true, false] {
            let what = format!("{rule:?}, in a bar {in_bar}");
            let mut r = ruled(rule);
            r.timings.menu_hover_close_ms = Some(97);
            let (mut window, [_, recent, _, _, close]) = opened(&r, in_bar)?;
            for (to, left) in [(AWAY, stay), (close, 1)] {
                let _ = click(&mut window, recent);
                go(&mut window, recent);
                assert_eq!(count(&mut window, in_bar), 2, "{what}: precondition");
                let start = iced_core::time::Instant::now();
                hover(&mut window, to);
                let _ = menus(&mut window, in_bar, (start, 2000), to);
                let now = menus(&mut window, in_bar, (start, 4000), to);
                assert_eq!(now, left, "{what}: to {to:?}");
            }
        }
    }
    Ok(())
}

/// GN-89.22: a title opens its menu at the left button's press and closes it
/// at the next, the release leaving it open; the other buttons and the
/// pointer alone open nothing. Let go on a row after the press on the title
/// that row runs, and the title has the focus; let go beside, nothing.
/// `iced_aw` opens and closes a title at the release.
#[test]
fn a_title_opens_at_its_press_and_closes_at_the_next() -> TestResult {
    let (_, [.., close]) = opened(&gtk(), true)?;
    let mut window = bar_window(&gtk())?;
    let file = titles(&window).first().ok_or("no File")?.center();
    go(&mut window, file);
    assert_eq!(open(&mut window).len(), 0, "the pointer on it");
    for button in [Pressed::Middle, Pressed::Right] {
        let _ = down(&mut window, button, file);
        let _ = up(&mut window, button, file);
        assert_eq!(open(&mut window).len(), 0, "{button:?}");
    }
    for (step, want) in [1, 0, 1].into_iter().enumerate() {
        let _ = down(&mut window, Pressed::Left, file);
        assert_eq!(open(&mut window).len(), want, "press {step}");
        let _ = shot(&mut window, at(file));
        let _ = up(&mut window, Pressed::Left, file);
        assert_eq!(open(&mut window).len(), want, "release {step}");
    }
    let _ = down(&mut window, Pressed::Left, file);
    assert_eq!(open(&mut window).len(), 0, "closed again");
    let _ = up(&mut window, Pressed::Left, file);

    for (to, told, left) in [(AWAY, 0, 1), (close, 1, 0)] {
        let _ = down(&mut window, Pressed::Left, file);
        let _ = shot(&mut window, at(file));
        go(&mut window, to);
        assert_eq!(up(&mut window, Pressed::Left, to), told, "let go at {to:?}");
        assert_eq!(open(&mut window).len(), left, "let go at {to:?}");
        if left == 1 {
            let _ = down(&mut window, Pressed::Left, AWAY);
            let _ = up(&mut window, Pressed::Left, AWAY);
        }
    }
    assert_eq!(focused_title(&window)?, Some(0), "after the row ran");
    Ok(())
}

/// GN-89.22 to GN-89.24: F10 gives the first title the focus, drawn as its
/// ring, and opens nothing; Left and Right go round the titles and Down, Up,
/// Return and Space open one, its first row current. In an open menu they go
/// to the neighbour's menu from a plain row, from a submenu too, and Escape
/// and a row that ran give the title the focus; Tab takes it. The title
/// without entries opens nothing and has the focus, the connector's choice.
/// Without the rule no key does anything on a closed bar.
#[test]
fn a_menu_bar_takes_gtks_keys() -> TestResult {
    let mut window = bar_window(&gtk())?;
    let none = mouse::Cursor::Unavailable;
    let frame = Event::Window(window::Event::RedrawRequested(
        iced_core::time::Instant::now(),
    ));
    let _ = send(&mut window, frame, none);
    let rest = shot(&mut window, none);
    // The key; its messages; the open title and its menu's current row; the
    // title that has the focus; the open menus.
    for (step, (key, told, title, lit, at_title, menus)) in [
        (Named::ArrowDown, 0, None, None, None, 0),
        (Named::F10, 0, None, None, Some(0), 0),
        (Named::F10, 0, None, None, Some(0), 0),
        (Named::Home, 0, None, None, Some(0), 0),
        (Named::Escape, 0, None, None, Some(0), 0),
        (Named::ArrowLeft, 0, None, None, Some(2), 0),
        (Named::ArrowRight, 0, None, None, Some(0), 0),
        (Named::ArrowDown, 0, Some(0), Some(0), None, 1),
        (Named::ArrowUp, 0, Some(0), Some(4), None, 1),
        (Named::ArrowRight, 0, None, None, Some(1), 0),
        (Named::ArrowDown, 0, None, None, Some(1), 0),
        (Named::ArrowLeft, 0, None, None, Some(0), 0),
        (Named::ArrowUp, 0, Some(0), Some(0), None, 1),
        (Named::ArrowLeft, 0, Some(2), Some(0), None, 1),
        (Named::Escape, 0, None, None, Some(2), 0),
        (Named::Escape, 0, None, None, Some(2), 0),
        (Named::Enter, 0, Some(2), Some(0), None, 1),
        (Named::Enter, 1, None, None, Some(2), 0),
        (Named::Space, 0, Some(2), Some(0), None, 1),
        (Named::ArrowRight, 0, Some(0), Some(0), None, 1),
        (Named::ArrowDown, 0, Some(0), Some(1), None, 1),
        (Named::ArrowRight, 0, Some(0), Some(0), None, 2),
        (Named::Escape, 0, None, None, Some(0), 0),
        (Named::ArrowDown, 0, Some(0), Some(0), None, 1),
        (Named::ArrowDown, 0, Some(0), Some(1), None, 1),
        (Named::ArrowRight, 0, Some(0), Some(0), None, 2),
        (Named::ArrowRight, 0, None, None, Some(1), 0),
        (Named::Tab, 0, None, None, None, 0),
        (Named::ArrowDown, 0, None, None, None, 0),
    ]
    .into_iter()
    .enumerate()
    {
        let what = format!("step {step}, {key:?}");
        assert_eq!(key_at(&mut window, key, AWAY), told, "{what}");
        let now = shot(&mut window, none);
        assert_eq!(open_title(&window)?, title, "{what}: the open title");
        assert_eq!(open(&mut window).len(), menus, "{what}: the menus");
        assert_eq!(current(&window)?.1, lit, "{what}: the current row");
        assert_eq!(focused_title(&window)?, at_title, "{what}: the focus");
        if menus == 0 {
            assert_eq!(now != rest, at_title.is_some(), "{what}: its ring");
        }
    }
    Ok(())
}

/// GN-89.18: right to left the titles stand from the right, and Right goes to
/// the next of them, on the left, with a menu open too. Were the keys the
/// screen's, Right from File would go round to the last.
#[test]
fn right_to_left_right_goes_to_the_next_title() -> TestResult {
    let mut r = gtk();
    r.context.direction = Direction::Rtl;
    let menu = || vec![Entry::new(&r, "Row").on_press_maybe(Some(()))];
    let menus = vec![
        (title("File"), menu()),
        (title("Edit"), menu()),
        (title("View"), menu()),
    ];
    let mut window = Window::new(framed(bar(&r, menus)?, None), SIZE)?;
    // The titles as they stand from the bar's left edge.
    let (view, edit, file) = (0, 1, 2);
    for (step, (key, title, at_title)) in [
        (Named::F10, None, Some(file)),
        (Named::ArrowRight, None, Some(edit)),
        (Named::ArrowLeft, None, Some(file)),
        (Named::ArrowDown, Some(file), None),
        (Named::ArrowRight, Some(edit), None),
        (Named::ArrowRight, Some(view), None),
        (Named::ArrowLeft, Some(edit), None),
    ]
    .into_iter()
    .enumerate()
    {
        let what = format!("step {step}, {key:?}");
        let _ = key_at(&mut window, key, AWAY);
        let _ = shot(&mut window, at(AWAY));
        assert_eq!(open_title(&window)?, title, "{what}: the open title");
        assert_eq!(focused_title(&window)?, at_title, "{what}: the focus");
    }
    Ok(())
}

/// A bar of File and View of GTK's over a text field that has the focus.
fn over_a_field() -> Result<Window<'static>, Box<dyn std::error::Error>> {
    let mut r = kde();
    r.menu.interaction = Some(MenuInteraction::GtkPopoverMenu);
    let menus = vec![("&File", rows(&r)), ("&View", rows(&r))];
    let field = iced_widget::text_input("", "abc")
        .id(widget::Id::new("field"))
        .on_input(|_| ())
        .width(200.0);
    let column = iced_widget::column![mnemonic_bar(&r, menus)?, field].spacing(40.0);
    let element = crate::window_scale(Some(1.0), framed(column, None));
    let mut window = Window::new(element, SIZE)?;
    window.focus("field");
    assert!(window.focused().is_some(), "precondition");
    Ok(window)
}

/// A field the application gives the focus as it answers a row that ran,
/// which iced does before the next redraw, keeps it, and the next key is the
/// field's. Did the title take the focus at that redraw, "Find" could not
/// give it to its field.
#[test]
fn a_field_focused_by_a_row_that_ran_keeps_the_focus() -> TestResult {
    let mut window = over_a_field()?;
    let _ = typed_at(&mut window, letter("f", Modifiers::ALT), AWAY);
    assert_eq!(open_title(&window)?, Some(0), "Alt+F");
    assert!(window.focused().is_none(), "the open menu has the focus");
    let enter = key_event(iced_core::keyboard::Key::Named(Named::Enter), None, false);
    assert_eq!(send_told(&mut window, enter, at(AWAY)).1, 1, "New ran");
    window.focus("field");
    let now = iced_core::time::Instant::now();
    let redraw = Event::Window(window::Event::RedrawRequested(now));
    let _ = send(&mut window, redraw, at(AWAY));
    let field = Some(widget::Id::new("field"));
    assert_eq!(window.focused(), field, "after the redraw");
    let _ = key_at(&mut window, Named::ArrowRight, AWAY);
    assert_eq!(window.focused(), field, "after a key");
    assert_eq!(focused_title(&window)?, None, "the title");
    Ok(())
}

/// Return or Space held on from the row it ran opens the title's menu no
/// more, and no widget behind the bar gets its repeats; pressed anew it opens
/// it. Was the repeat a press, the menu would open and close while the key is
/// down.
#[test]
fn a_key_held_on_from_a_row_opens_no_menu() -> TestResult {
    for named in [Named::Enter, Named::Space] {
        let key = iced_core::keyboard::Key::Named(named);
        let mut window = bar_window(&gtk())?;
        for open in [Named::F10, Named::ArrowDown] {
            let _ = key_at(&mut window, open, AWAY);
            let _ = shot(&mut window, at(AWAY));
        }
        assert_eq!(key_at(&mut window, named, AWAY), 1, "{named:?}: New ran");
        assert_eq!(focused_title(&window)?, Some(0), "{named:?}: precondition");
        let held = key_event(key, None, true);
        assert!(
            send(&mut window, held, at(AWAY)),
            "{named:?}: the repeat is used up"
        );
        let _ = shot(&mut window, at(AWAY));
        assert_eq!(open_title(&window)?, None, "{named:?}: the repeat");
        assert_eq!(focused_title(&window)?, Some(0), "{named:?}: the focus");
        let _ = key_at(&mut window, named, AWAY);
        assert_eq!(open_title(&window)?, Some(0), "{named:?}: pressed anew");
    }
    Ok(())
}

/// A title given the focus takes it from a text field that held it, by F10
/// and as its menu closes at Escape (GN-89.22, GN-89.24). Did the field keep
/// it, Right would move the field's caret and take the focus off the title.
#[test]
fn a_title_takes_the_focus_from_a_field() -> TestResult {
    for by_f10 in [true, false] {
        let what = format!("by F10 {by_f10}");
        let mut window = over_a_field()?;
        if by_f10 {
            let _ = key_at(&mut window, Named::F10, AWAY);
        } else {
            let _ = typed_at(&mut window, letter("f", Modifiers::ALT), AWAY);
            assert_eq!(open_title(&window)?, Some(0), "{what}: Alt+F");
            let _ = key_at(&mut window, Named::Escape, AWAY);
        }
        assert_eq!(focused_title(&window)?, Some(0), "{what}");
        assert!(window.focused().is_none(), "{what}: the field's");
        let _ = key_at(&mut window, Named::ArrowRight, AWAY);
        assert_eq!(focused_title(&window)?, Some(1), "{what}: Right");
    }
    Ok(())
}

/// GN-89.16, GN-89.22: in an open menu a marked letter runs its row, with Alt
/// it does nothing, and a letter that marks another title does nothing with
/// Alt or without. KDE's runs the row with Alt too. Return held on from
/// opening a submenu does not run the submenu's row, the connector's choice.
#[test]
fn a_marked_letter_runs_its_row_without_alt() -> TestResult {
    let mut r = kde();
    r.menu.interaction = Some(MenuInteraction::GtkPopoverMenu);
    let (mut window, _) = s1_bar(&r)?;
    let _ = typed_at(&mut window, letter("f", Modifiers::ALT), AWAY);
    let _ = shot(&mut window, at(AWAY));
    for (typed, held) in [
        ("r", Modifiers::ALT),
        ("e", Modifiers::ALT),
        ("e", Modifiers::empty()),
    ] {
        let what = format!("{held:?} {typed}");
        assert_eq!(
            typed_at(&mut window, letter(typed, held), AWAY),
            0,
            "{what}"
        );
        assert_eq!(open(&mut window).len(), 1, "{what}");
        assert_eq!(current(&window)?, (Vec::new(), Some(0)), "{what}");
    }
    let _ = typed_at(&mut window, letter("r", Modifiers::empty()), AWAY);
    let _ = shot(&mut window, at(AWAY));
    assert_eq!(open(&mut window).len(), 2, "the marked letter of Recent");
    let again = key_event(keyboard::Key::Named(Named::Enter), None, true);
    assert_eq!(typed_at(&mut window, again, AWAY), 0, "Return held on");
    assert_eq!(open(&mut window).len(), 2, "Return held on");
    let alpha = letter("a", Modifiers::empty());
    assert_eq!(typed_at(&mut window, alpha, AWAY), 1, "a runs Alpha");
    assert_eq!(open(&mut window).len(), 0, "closed");
    Ok(())
}

/// In a context menu Left and Right do nothing on a row that opens no
/// submenu (GN-89.17), and in one cut to its window End and the page keys
/// scroll the rows, the current one kept, and Home back (GN-89.15). KDE's
/// Home and End move the current row.
#[test]
fn a_context_menus_end_scrolls_and_keeps_the_row() -> TestResult {
    let mut r = gtk();
    r.menu.page_scroll = Some(0.9);
    let (mut window, _) = opened(&r, false)?;
    for key in [Named::ArrowLeft, Named::ArrowRight] {
        let _ = key_at(&mut window, key, AWAY);
        assert_eq!(row(&window, false)?, Some(0), "{key:?}");
        assert_eq!(count(&mut window, false), 1, "{key:?}");
    }
    let many: Vec<_> = (0..60)
        .map(|at| Entry::new(&r, &format!("Row {at}")).on_press_maybe(Some(())))
        .collect();
    let mut window = context_window_of(&r, many)?;
    right_click(&mut window, Point::new(100.0, 80.0));
    let none = mouse::Cursor::Unavailable;
    let start = shot(&mut window, none);
    for (key, moved) in [
        (Named::End, true),
        (Named::Home, false),
        (Named::PageDown, true),
        (Named::PageUp, false),
    ] {
        let _ = key_at(&mut window, key, AWAY);
        assert_eq!(shot(&mut window, none) != start, moved, "{key:?}");
        assert_eq!(row(&window, false)?, Some(0), "{key:?}");
    }
    Ok(())
}

/// KDE's menus keep their own: a title opens at the release, F10 gives no
/// title the focus, the right button runs no row, and the row the pointer
/// left is current no more.
#[test]
fn kdes_menus_keep_their_own_presses() -> TestResult {
    let r = ruled(MenuInteraction::QMenu);
    let mut window = bar_window(&r)?;
    let _ = key_at(&mut window, Named::F10, AWAY);
    assert_eq!(focused_title(&window)?, None, "F10");
    let file = titles(&window).first().ok_or("no File")?.center();
    go(&mut window, file);
    let _ = down(&mut window, Pressed::Left, file);
    assert_eq!(open(&mut window).len(), 0, "the press");
    let _ = up(&mut window, Pressed::Left, file);
    assert_eq!(open(&mut window).len(), 1, "the release");

    let (mut window, [new, .., close]) = opened(&r, true)?;
    go(&mut window, new);
    let _ = down(&mut window, Pressed::Right, new);
    assert_eq!(up(&mut window, Pressed::Right, new), 0, "the right button");
    assert_eq!(open(&mut window).len(), 1, "the right button");
    go(&mut window, close);
    go(&mut window, AWAY);
    let _ = key_at(&mut window, Named::ArrowUp, AWAY);
    assert_eq!(row(&window, true)?, Some(4), "Up, from none");
    let shifted = held_key(
        keyboard::Key::Named(Named::ArrowDown),
        None,
        false,
        Modifiers::CTRL,
    );
    let _ = typed_at(&mut window, shifted, AWAY);
    assert_eq!(row(&window, true)?, Some(4), "Ctrl+Down");
    Ok(())
}
