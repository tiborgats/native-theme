//! The focus of WinUI's menus under the pointer's waits, its look as drawn,
//! and on the titles of a bar.

use iced_core::time::Instant;

use super::*;
use crate::widgets::menu::tests::lit::menus;

/// The pointer where it is on no menu.
const AWAY: Point = Point::new(480.0, 390.0);

/// A File menu in a bar, or a context menu, of [`rows`], opened by the
/// pointer: the window and the rows' boxes.
fn opened(
    r: &ResolvedTheme,
    in_bar: bool,
) -> Result<(Window<'static>, Vec<Rectangle>), Box<dyn std::error::Error>> {
    let mut window = if in_bar {
        let menus = vec![(title("File"), rows(r)), (title("View"), rows(r))];
        let mut window = Window::new(framed(bar(r, menus)?, None), SIZE)?;
        let file = titles(&window).first().ok_or("no File")?.center();
        let _ = click(&mut window, file);
        window
    } else {
        let mut window = context_window_of(r, rows(r))?;
        right_click(&mut window, Point::new(100.0, 80.0));
        window
    };
    hover(&mut window, AWAY);
    let _ = shot(&mut window, mouse::Cursor::Unavailable);
    let boxes = if in_bar {
        open(&mut window).into_iter().next().map(|menu| menu.rows)
    } else {
        context_open(&mut window).map(|(_, rows)| rows)
    };
    Ok((window, boxes.ok_or("not open")?))
}

/// The submenus' rows the focus leads through, the focused row, and whether
/// its look shows.
fn focus(
    window: &Window<'_>,
    in_bar: bool,
) -> Result<(Vec<usize>, Option<usize>, bool), &'static str> {
    fn shown(tree: &Tree) -> Option<bool> {
        if tree.tag == tree::Tag::of::<ContextWait>() {
            return Some(tree.state.downcast_ref::<ContextWait>().focused.shown);
        }
        tree.children.iter().find_map(shown)
    }
    if in_bar {
        let (rows, row) = current(window)?;
        return Ok((rows, row, bar_kept(window)?.0));
    }
    let (rows, row) = context_led(window)?;
    Ok((rows, row, shown(&window.tree).ok_or("no context menu")?))
}

/// E54, E126: a submenu opens the theme's time after the pointer came to
/// rest on its row and has the focus on its first row; it closes the theme's
/// time after the pointer went to another row, the focus back on the row it
/// opened from. Neither shows the focus, a key's move in the submenu having
/// shown it between them. Did the focus not follow, it would stay on the
/// menu's first row, and then in a submenu no longer open.
#[test]
fn the_focus_follows_the_submenus_the_pointer_opens() -> TestResult {
    let mut r = ruled();
    r.timings.menu_hover_open_ms = Some(400);
    r.timings.menu_hover_close_ms = Some(400);
    for in_bar in [true, false] {
        let what = format!("in a bar {in_bar}");
        let (mut window, boxes) = opened(&r, in_bar)?;
        let [_, recent, _, _, close] = boxes[..] else {
            return Err("not five rows".into());
        };
        let (recent, close) = (recent.center(), close.center());
        let start = Instant::now();
        let go = |window: &mut Window<'_>, point: Point| {
            let moved = Event::Mouse(mouse::Event::CursorMoved { position: point });
            let _ = send(window, moved, at(point));
        };
        go(&mut window, recent);
        for (after, open) in [(0, 1), (399, 1)] {
            let now = menus(&mut window, in_bar, (start, after), recent);
            assert_eq!(now, open, "{what}: at rest {after} ms");
            let first = (Vec::new(), Some(0), false);
            assert_eq!(focus(&window, in_bar)?, first, "{what}: {after} ms");
        }
        let _ = menus(&mut window, in_bar, (start, 401), recent);
        let now = menus(&mut window, in_bar, (start, 402), recent);
        assert_eq!(now, 2, "{what}: at rest 400 ms");
        let sub = (vec![1], Some(0), false);
        assert_eq!(focus(&window, in_bar)?, sub, "{what}: the submenu's");

        let _ = key_at(&mut window, Named::ArrowDown, recent);
        let moved = (vec![1], Some(1), true);
        assert_eq!(focus(&window, in_bar)?, moved, "{what}: a key's move");

        go(&mut window, close);
        for after in [1000, 1399] {
            let now = menus(&mut window, in_bar, (start, after), close);
            assert_eq!(now, 2, "{what}: gone {after} ms");
        }
        let _ = menus(&mut window, in_bar, (start, 1401), close);
        let now = menus(&mut window, in_bar, (start, 1402), close);
        assert_eq!(now, 1, "{what}: gone 400 ms");
        let back = (Vec::new(), Some(1), false);
        assert_eq!(focus(&window, in_bar)?, back, "{what}: back");
    }
    Ok(())
}

/// The focus as drawn, the pointer away: the first row's has no look where
/// the pointer opened the menu (E53), a ring where a key gave it, and the
/// row Enter is held down on is drawn pressed (E51), its message sent at the
/// release; a focused title has a ring until Tab. Each picture would be as
/// the one before it were the ring or the held row not drawn.
#[test]
fn the_focus_is_drawn_where_a_key_gave_it() -> TestResult {
    let r = ruled();
    let fill = |state| crate::state_fill_of(&r.menu.item(state), "fill");
    assert_ne!(fill(WidgetState::PRESSED)?, fill(WidgetState::NONE)?);
    assert!(menu_look(&r)?.rings.iter().all(Option::is_some), "no ring");
    let none = mouse::Cursor::Unavailable;
    for in_bar in [true, false] {
        let what = format!("in a bar {in_bar}");
        let (mut window, _) = opened(&r, in_bar)?;
        let by_pointer = shot(&mut window, none);
        assert!(shot(&mut window, none) == by_pointer, "{what}: at rest");
        let _ = key_at(&mut window, Named::ArrowDown, AWAY);
        let _ = key_at(&mut window, Named::ArrowUp, AWAY);
        assert_eq!(focus(&window, in_bar)?, (Vec::new(), Some(0), true));
        let by_key = shot(&mut window, none);
        assert!(by_key != by_pointer, "{what}: no ring");
        let _ = key_at(&mut window, Named::Enter, AWAY);
        let held = shot(&mut window, none);
        assert!(held != by_key, "{what}: not drawn pressed");
        assert_eq!(typed_at(&mut window, release(Named::Enter), AWAY), 1);

        if in_bar {
            let closed = shot(&mut window, none);
            let file = titles(&window).first().ok_or("no File")?.center();
            let _ = click(&mut window, file);
            hover(&mut window, AWAY);
            let _ = key_at(&mut window, Named::Escape, AWAY);
            assert_eq!(bar_kept(&window)?.1, Some(0), "the title's");
            let title = shot(&mut window, none);
            assert!(title != closed, "no ring round the title");
            let _ = key_at(&mut window, Named::Tab, AWAY);
            assert!(shot(&mut window, none) == closed, "the ring after Tab");
        }
    }
    Ok(())
}

/// E55: Left and Right in a title's menu go to the next title but on a row
/// that opens a submenu, where Left does nothing and Right opens it.
#[test]
fn left_on_a_submenus_row_stays_in_the_menu() -> TestResult {
    let r = ruled();
    let (mut window, _) = opened(&r, true)?;
    let _ = key_at(&mut window, Named::ArrowDown, AWAY);
    let _ = key_at(&mut window, Named::ArrowLeft, AWAY);
    assert_eq!(open_title(&window)?, Some(0), "on Recent");
    assert_eq!(current(&window)?, (Vec::new(), Some(1)), "on Recent");
    let _ = key_at(&mut window, Named::ArrowUp, AWAY);
    let _ = key_at(&mut window, Named::ArrowLeft, AWAY);
    assert_eq!(open_title(&window)?, Some(1), "on New");
    Ok(())
}

/// A menu opened from the focused title gives it the focus back however it
/// closes, by a row a key or a click runs, a press outside it or Escape, and
/// Right then goes on to the next title; the title a click opened while none
/// had the focus has none after but by Escape (E55). Were Escape the only
/// way back, Right would do nothing after the others.
#[test]
fn a_closed_menu_gives_its_title_the_focus_back() -> TestResult {
    let r = ruled();
    for focused in [true, false] {
        for way in ["a key's row", "a clicked row", "a press outside", "Escape"] {
            let what = format!("{way}, the title focused before: {focused}");
            let (mut window, _) = opened(&r, true)?;
            if focused {
                let _ = key_at(&mut window, Named::Escape, AWAY);
                assert_eq!(bar_kept(&window)?.1, Some(0), "{what}: precondition");
                let _ = key_at(&mut window, Named::ArrowDown, AWAY);
            }
            let _ = shot(&mut window, at(AWAY));
            let menus = open(&mut window);
            let close = menus.first().and_then(|menu| menu.rows.last());
            let close = close.ok_or("no Close")?.center();
            match way {
                "a key's row" => {
                    let _ = key_at(&mut window, Named::Enter, AWAY);
                    let told = typed_at(&mut window, release(Named::Enter), AWAY);
                    assert_eq!(told, 1, "{what}");
                }
                "a clicked row" => assert_eq!(click(&mut window, close), 1, "{what}"),
                "a press outside" => press_at(&mut window, AWAY),
                _ => {
                    let _ = key_at(&mut window, Named::Escape, AWAY);
                }
            }
            let _ = shot(&mut window, at(AWAY));
            assert_eq!(open(&mut window).len(), 0, "{what}: closed");
            let back = focused || way == "Escape";
            assert_eq!(bar_kept(&window)?.1, back.then_some(0), "{what}");
            let _ = key_at(&mut window, Named::ArrowRight, AWAY);
            assert_eq!(bar_kept(&window)?.1, back.then_some(1), "{what}: Right");
        }
    }
    Ok(())
}

/// E116 while a text field holds the focus, the menu opened by Alt and its
/// letter: Right comes to a title with no entries, which opens nothing, and
/// goes on from it; a key the title does not take gives the keys back to the
/// field. Without the keys lent to the title the second Right would be the
/// field's; handed to the title after the field it would move the field's
/// caret too, as Right does once the field has the keys again. Down on a
/// lent title opens its menu.
#[test]
fn an_empty_title_has_the_keys_while_a_field_has_the_focus() -> TestResult {
    use iced_widget::text_input::{self, Value, cursor};
    type Input = text_input::State<<iced::Renderer as iced_core::text::Renderer>::Paragraph>;
    fn caret(tree: &Tree) -> Option<usize> {
        if tree.tag == tree::Tag::of::<Input>() {
            let input = tree.state.downcast_ref::<Input>();
            return match input.cursor().state(&Value::new("abc")) {
                cursor::State::Index(at) => Some(at),
                cursor::State::Selection { .. } => None,
            };
        }
        tree.children.iter().find_map(caret)
    }
    let mut r = kde();
    r.menu.interaction = Some(MenuInteraction::WinUiMenuFlyout);
    let menus = vec![
        ("&File", rows(&r)),
        ("&Empty", Vec::new()),
        ("&View", rows(&r)),
    ];
    let field = iced_widget::text_input("", "abc")
        .id(widget::Id::new("field"))
        .on_input(|_| ())
        .width(200.0);
    let column = iced_widget::column![mnemonic_bar(&r, menus)?, field].spacing(40.0);
    let element = crate::window_scale(Some(1.0), framed(column, None));
    let mut window = Window::new(element, SIZE)?;
    window.focus("field");
    let _ = typed_at(&mut window, letter("f", Modifiers::ALT), AWAY);
    assert_eq!(open_title(&window)?, Some(0), "Alt+F");
    for (title, what) in [(1, "the first Right"), (2, "the second")] {
        window.operate(
            &mut widget::operation::text_input::move_cursor_to_front::<()>(widget::Id::new(
                "field",
            )),
        );
        let _ = key_at(&mut window, Named::ArrowRight, AWAY);
        assert_eq!(open_title(&window)?, None, "{what}");
        assert_eq!(bar_kept(&window)?.1, Some(title), "{what}");
        assert_eq!(caret(&window.tree), Some(0), "{what}: the field's caret");
    }
    let _ = key_at(&mut window, Named::Home, AWAY);
    assert_eq!(bar_kept(&window)?.1, None, "after Home");
    assert!(window.focused().is_some(), "the field's focus");
    let _ = key_at(&mut window, Named::ArrowRight, AWAY);
    assert_eq!(caret(&window.tree), Some(1), "the field has the keys again");

    let _ = typed_at(&mut window, letter("f", Modifiers::ALT), AWAY);
    for (key, open) in [
        (Named::ArrowRight, None),
        (Named::ArrowRight, None),
        (Named::ArrowDown, Some(2)),
    ] {
        let _ = key_at(&mut window, key, AWAY);
        assert_eq!(open_title(&window)?, open, "{key:?}");
    }
    Ok(())
}
