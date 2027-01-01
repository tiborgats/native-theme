//! The keys of an editable combo box by the platform
//! `combo_box.interaction` names.

use iced_core::keyboard::key::Named;
use native_theme::ComboBoxInteraction;

use super::*;
use crate::widgets::drop_down::tests::held_key;

/// Focused, its text Charlie, AppKit's box stays closed until Down opens
/// it; Alt+Down, F4 and typing do not (F2I-5.2), and no key chooses while
/// it is closed. GTK's opens by Alt+Down alone, and Down and Up take the
/// option after and before (GN-92.26). Where no interaction is
/// stated the list shows with the focus, as iced's own; without the rules
/// these two would too.
#[test]
fn closed_keys_open_or_type_by_platform() -> TestResult {
    let all: Vec<String> = ["Alpha", "Bravo", "Charlie", "Delta", "Echo"]
        .map(str::to_owned)
        .to_vec();
    for (interaction, follows) in [
        (Some(ComboBoxInteraction::NsPopUpButton), false),
        (Some(ComboBoxInteraction::GtkDropDown), false),
        (None, true),
    ] {
        let appkit = interaction == Some(ComboBoxInteraction::NsPopUpButton);
        let gtk = interaction == Some(ComboBoxInteraction::GtkDropDown);
        let mut r = kde();
        r.combo_box.interaction = interaction;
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
            let opens = appkit && name == "Down" || gtk && name == "Alt+Down";
            let chooses: &[&str] = match name {
                "Down" if gtk => &["Delta"],
                "Up" if gtk => &["Bravo"],
                _ => &[],
            };
            assert_eq!(is_open(&window), opens, "{what}: open");
            let used = opens || !chooses.is_empty();
            assert!(captured || !used, "{what}: passed on");
            let types = matches!(name, "Space" | "D");
            assert_eq!(!typed.borrow().is_empty(), types, "{what}: typed");
            assert_eq!(*picked.borrow(), chooses, "{what}: chose");
        }
    }
    Ok(())
}

/// What is selected of `text`, the field's, or the caret's place twice.
fn selection(window: &Window<'_>, text: &str) -> Option<(usize, usize)> {
    let combo = window.tree.children.first()?;
    let (_, caret) =
        input_of::<<iced::Renderer as text::Renderer>::Paragraph>(combo.children.first()?)?;
    Some(match caret.state(&Value::new(text)) {
        cursor::State::Index(at) => (at, at),
        cursor::State::Selection { start, end } => (start, end),
    })
}

/// The middle of the arrow's column.
fn arrow(window: &Window<'_>, r: &ResolvedTheme) -> Result<Point, Box<dyn std::error::Error>> {
    let at = field(window).ok_or("no field")?;
    let look = drop_down_look(r)?;
    let size = look.text_size.ok_or("no text size")?;
    Ok(look.edit_column_in(at, size).center())
}

/// The press on the arrow of GTK's box takes the focus from the field, whose
/// caret stays, and opens nothing; the release opens the list on its first
/// row, not on the text's, the field without the focus, so that a letter
/// types nothing. As it closes, by Escape, a second press, a row clicked or
/// one taken by the keys, the field has the focus, all of its text selected
/// (GN-92.22).
#[test]
fn gtks_arrow_takes_the_focus_and_gives_it_to_the_field() -> TestResult {
    let all: Vec<String> = ["Alpha", "Bravo", "Charlie", "Delta", "Echo"]
        .map(str::to_owned)
        .to_vec();
    let mut r = kde();
    r.combo_box.interaction = Some(ComboBoxInteraction::GtkDropDown);
    let cases: [(&str, &[Named], &[&str]); 6] = [
        ("Escape", &[Named::Escape], &[]),
        ("a second press", &[], &[]),
        ("a click on a row", &[], &["Delta"]),
        ("Enter", &[Named::Enter], &["Alpha"]),
        ("Down, Enter", &[Named::ArrowDown, Named::Enter], &["Bravo"]),
        (
            "End, Up, Enter",
            &[Named::End, Named::ArrowUp, Named::Enter],
            &["Delta"],
        ),
    ];
    for focused in [false, true] {
        for (how, keys, want) in cases {
            let what = format!("{how}, the field focused {focused}");
            let (typed, picked) = (Picked::default(), Picked::default());
            let ours = combo_box(&r, &all, "Charlie", &typed, &picked)?;
            let mut window = Window::new(framed(ours, None), SIZE)?;
            if focused {
                window.focus(ID);
            }
            window.operate(&mut widget::operation::text_input::move_cursor_to::<()>(
                widget::Id::new(ID),
                2,
            ));
            let position = arrow(&window, &r)?;
            let to = mouse::Cursor::Available(position);
            let down = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
            let up = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
            assert!(send(&mut window, down, to), "{what}: the press");
            assert!(!is_open(&window), "{what}: the press opens nothing");
            assert_eq!(window.focused(), None, "{what}: the field's focus");
            assert!(window.holds_focus(), "{what}: the arrow's focus");
            assert!(send(&mut window, up, to), "{what}: the release");
            let _ = window.redraw_at(Instant::now());
            assert!(is_open(&window), "{what}: the release opens");
            let current = state(&window).and_then(|s| s.list.current.get());
            assert_eq!(current, Some(0), "{what}: the first row");
            assert!(letter(&mut window, "x"), "{what}: a letter is the list's");
            assert!(typed.borrow().is_empty(), "{what}: a letter types");
            assert_eq!(selection(&window, "Charlie"), Some((2, 2)), "{what}");

            match how {
                "a second press" => {
                    let _ = press(&mut window, position);
                }
                "a click on a row" => {
                    let (_, rows) = list(&mut window).ok_or("no list")?;
                    let row = rows.height / 5.0;
                    let delta = Point::new(rows.center_x(), rows.y + 3.5 * row);
                    let _ = press(&mut window, delta);
                }
                _ => {
                    for key in keys {
                        assert!(named(&mut window, *key), "{what}: {key:?}");
                    }
                }
            }
            assert!(!is_open(&window), "{what}: closed");
            assert_eq!(*picked.borrow(), want, "{what}: taken");
            let text = want.first().copied().unwrap_or("Charlie");
            let ours = combo_box(&r, &all, text, &typed, &picked)?;
            window.rebuild(framed(ours, None));
            let _ = window.redraw_at(Instant::now());
            assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{what}");
            let whole = Some((0, text.len()));
            assert_eq!(selection(&window, text), whole, "{what}: selected");
        }
    }
    Ok(())
}

/// A press let go beside GTK's arrow opens nothing and leaves the focus on
/// the arrow, from which Shift+Tab goes back to the field; a press on the text
/// gives it the focus.
#[test]
fn gtks_arrow_let_go_beside_it_keeps_the_focus() -> TestResult {
    let all = fruit();
    let mut r = kde();
    r.combo_box.interaction = Some(ComboBoxInteraction::GtkDropDown);
    let (typed, picked) = (Picked::default(), Picked::default());
    let ours = combo_box(&r, &all, "Banana", &typed, &picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    let position = arrow(&window, &r)?;
    let down = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let up = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    let beside = mouse::Cursor::Available(Point::new(390.0, 5.0));
    for by_tab in [true, false] {
        let _ = send(
            &mut window,
            down.clone(),
            mouse::Cursor::Available(position),
        );
        let _ = send(&mut window, up.clone(), beside);
        assert!(!is_open(&window), "{by_tab}");
        assert_eq!(window.focused(), None, "{by_tab}");
        assert!(window.holds_focus(), "{by_tab}");
        if by_tab {
            window.operate_chained(widget::operation::focusable::focus_previous::<()>());
        } else {
            let at = field(&window).ok_or("no field")?;
            let _ = press(&mut window, Point::new(at.x + 20.0, at.center_y()));
        }
        assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{by_tab}");
        let beside = state(&window).map(|s| s.beside);
        assert_eq!(beside, Some(Beside::Nowhere), "{by_tab}");
    }
    Ok(())
}

/// GTK's box over the five names, its text Charlie, the focus on the field,
/// the caret after its second letter.
fn gtk_box<'a>(
    all: &'a [String],
    picked: &Picked,
) -> Result<(ResolvedTheme, Window<'a>), Box<dyn std::error::Error>> {
    let mut r = kde();
    r.combo_box.interaction = Some(ComboBoxInteraction::GtkDropDown);
    let ours = combo_box(&r, all, "Charlie", &Picked::default(), picked)?;
    let mut window = Window::new(framed(ours, None), SIZE)?;
    window.focus(ID);
    window.operate(&mut widget::operation::text_input::move_cursor_to::<()>(
        widget::Id::new(ID),
        2,
    ));
    Ok((r, window))
}

fn names() -> Vec<String> {
    ["Alpha", "Bravo", "Charlie", "Delta", "Echo"]
        .map(str::to_owned)
        .to_vec()
}

fn beside(window: &Window<'_>) -> Option<Beside> {
    state(window).map(|s| s.beside)
}

/// The Tab after GTK's field stops at its arrow, where Space, Enter and
/// Alt+Down open the list on its first row and Down and Up take the option
/// after and before, the focus staying on the arrow and the caret at the
/// start; F4 does nothing. From the field Alt+Down opens, and the caret goes
/// to the start with Down too (GN-92.26). Were the arrow no stop, the focus
/// would leave the box.
#[test]
fn gtks_arrow_has_keys_of_its_own() -> TestResult {
    let all = names();
    let alt_down = held_key(
        keyboard::Key::Named(Named::ArrowDown),
        None,
        false,
        keyboard::Modifiers::ALT,
    );
    let plain = |named| key_event(keyboard::Key::Named(named), None, false);
    let cases: [(&str, Event, bool, &[&str]); 6] = [
        ("Space", plain(Named::Space), true, &[]),
        ("Enter", plain(Named::Enter), true, &[]),
        ("Alt+Down", alt_down, true, &[]),
        ("Down", plain(Named::ArrowDown), false, &["Delta"]),
        ("Up", plain(Named::ArrowUp), false, &["Bravo"]),
        ("F4", plain(Named::F4), false, &[]),
    ];
    for on_arrow in [true, false] {
        for (name, event, opens, chooses) in cases.clone() {
            if !on_arrow && matches!(name, "Space" | "Enter") {
                continue;
            }
            let what = format!("{name}, on the arrow {on_arrow}");
            let picked = Picked::default();
            let (_, mut window) = gtk_box(&all, &picked)?;
            if on_arrow {
                let _ = named(&mut window, Named::Tab);
                window.operate_chained(widget::operation::focusable::focus_next::<()>());
                assert_eq!(beside(&window), Some(Beside::Arrow), "{what}: the Tab");
                assert_eq!(window.focused(), None, "{what}: the field's focus");
            }
            let captured = send(&mut window, event, mouse::Cursor::Unavailable);
            assert_eq!(captured, name != "F4", "{what}: used up");
            assert_eq!(is_open(&window), opens, "{what}: open");
            assert_eq!(*picked.borrow(), chooses, "{what}: chose");
            if opens {
                let current = state(&window).and_then(|s| s.list.current.get());
                assert_eq!(current, Some(0), "{what}: the first row");
                assert_eq!(beside(&window), Some(Beside::List), "{what}");
                assert!(named(&mut window, Named::Escape), "{what}: Escape");
                let _ = window.redraw_at(Instant::now());
                assert_eq!(window.focused(), Some(widget::Id::new(ID)), "{what}");
                assert_eq!(selection(&window, "Charlie"), Some((0, 7)), "{what}");
                continue;
            }
            let stays = if on_arrow {
                Beside::Arrow
            } else {
                Beside::Nowhere
            };
            assert_eq!(beside(&window), Some(stays), "{what}: the focus");
            assert!(window.holds_focus(), "{what}: the focus");
            let caret = if name == "F4" { 2 } else { 0 };
            let at = Some((caret, caret));
            assert_eq!(selection(&window, "Charlie"), at, "{what}: the caret");
        }
    }
    Ok(())
}

/// A press beside GTK's open list closes it and is used up, on the window,
/// the field's text and its arrow, whose release opens nothing; the field has
/// the focus, all of its text selected (GN-92.24, GN-92.25). A press on a
/// row takes it before the release (GN-92.29).
#[test]
fn a_press_closes_gtks_open_list() -> TestResult {
    let all = names();
    for place in ["the window", "the text", "the arrow", "a row"] {
        let picked = Picked::default();
        let (r, mut window) = gtk_box(&all, &picked)?;
        let (at, arrow) = (field(&window).ok_or("no field")?, arrow(&window, &r)?);
        let _ = press(&mut window, arrow);
        assert!(is_open(&window), "{place}: open");
        let position = match place {
            "the window" => Point::new(390.0, 5.0),
            "the text" => Point::new(at.x + 20.0, at.center_y()),
            "the arrow" => arrow,
            _ => {
                let (_, rows) = list(&mut window).ok_or("no list")?;
                Point::new(rows.center_x(), rows.y + 3.5 * rows.height / 5.0)
            }
        };
        let to = mouse::Cursor::Available(position);
        let down = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let up = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        assert!(send(&mut window, down, to), "{place}: used up");
        let want: &[&str] = if place == "a row" { &["Delta"] } else { &[] };
        for (when, event) in [("the press", None), ("the release", Some(up))] {
            if let Some(event) = event {
                let _ = send(&mut window, event, to);
            }
            let _ = window.redraw_at(Instant::now());
            assert!(!is_open(&window), "{place}: {when}");
            assert_eq!(*picked.borrow(), want, "{place}: {when}");
            assert_eq!(
                window.focused(),
                Some(widget::Id::new(ID)),
                "{place}: {when}"
            );
            let whole = Some((0, 7));
            assert_eq!(selection(&window, "Charlie"), whole, "{place}: {when}");
        }
    }
    Ok(())
}

/// The open list of GTK's box marks its first row alone, not Charlie's, the
/// chosen one's, and then the row the focus goes to, by a key or the pointer
/// (GN-92.27). Without the rule Charlie's would be marked, or the pointer's
/// beside the focus's.
#[test]
fn gtks_open_list_marks_the_row_with_the_focus() -> TestResult {
    let all = names();
    let picked = Picked::default();
    let (r, mut window) = gtk_box(&all, &picked)?;
    let position = arrow(&window, &r)?;
    let _ = press(&mut window, position);
    let (_, area) = list(&mut window).ok_or("no list")?;
    let height = area.height / 5.0;
    let x = (area.x + area.width - 6.0).floor();
    let y = |row: f32| (area.y + (row + 0.5) * height).floor();
    let fills = |window: &mut Window<'_>| {
        let pixels = shot(window);
        [0.0, 1.0, 2.0, 3.0, 4.0].map(|row| px(&pixels, x, y(row)))
    };
    let marked = |fills: [Option<[u8; 3]>; 5], row: usize| {
        let others = fills.iter().enumerate().filter(|(at, _)| *at != row);
        let plain: Vec<_> = others.map(|(_, fill)| *fill).collect();
        plain.iter().all(|fill| *fill == plain[0]) && fills[row] != plain[0]
    };
    let opened = fills(&mut window);
    assert!(marked(opened, 0), "opened: {opened:?}");
    assert!(named(&mut window, Named::ArrowDown));
    let down = fills(&mut window);
    assert!(marked(down, 1), "Down: {down:?}");
    let on_third = Point::new(x, y(3.0));
    let moves = Event::Mouse(mouse::Event::CursorMoved { position: on_third });
    let _ = send(&mut window, moves, mouse::Cursor::Available(on_third));
    let pointed = fills(&mut window);
    assert!(marked(pointed, 3), "the pointer: {pointed:?}");
    Ok(())
}

/// The smallest box that holds every pixel two shots of a window of [`SIZE`]
/// differ in.
fn changed(a: &[u8], b: &[u8]) -> Option<Rectangle> {
    let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0, 0);
    for y in 0..SIZE.height as u32 {
        for x in 0..SIZE.width as u32 {
            if px(a, x as f32, y as f32) != px(b, x as f32, y as f32) {
                (left, top) = (left.min(x), top.min(y));
                (right, bottom) = (right.max(x + 1), bottom.max(y + 1));
            }
        }
    }
    (left < right).then(|| Rectangle {
        x: left as f32,
        y: top as f32,
        width: (right - left) as f32,
        height: (bottom - top) as f32,
    })
}

/// adwaita's focus ring goes round the part with the focus alone, the text's
/// or the arrow's, 36 wide, each at that part's own edges, and there is none
/// while the list is open; a press gives the arrow none (GN-92.28). One ring
/// for both would reach across the line between them.
#[test]
fn adwaita_rings_the_part_with_the_focus() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let all = names();
    let made = || combo_box(&r, &all, "", &Picked::default(), &Picked::default());
    let rest = shot(&mut Window::new(framed(made()?, None), SIZE)?);
    let mut window = Window::new(framed(made()?, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let arrow_part = Rectangle {
        x: at.x + at.width - 36.0,
        width: 36.0,
        ..at
    };
    let text_part = Rectangle {
        width: at.width - 36.0,
        ..at
    };
    for part in [text_part, arrow_part] {
        let _ = named(&mut window, Named::Tab);
        window.operate_chained(widget::operation::focusable::focus_next::<()>());
        let ringed = shot(&mut window);
        assert_eq!(changed(&rest, &ringed), Some(part));
    }
    assert!(named(&mut window, Named::Space));
    let _ = shot(&mut window);
    assert!(is_open(&window));
    let held = state(&window).map(|s| s.rings.map(|focus| focus.field));
    assert_eq!(held, Some([false; 2]), "the list open");

    let mut window = Window::new(framed(made()?, None), SIZE)?;
    let position = arrow(&window, &r)?;
    let down = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let _ = send(&mut window, down, mouse::Cursor::Available(position));
    assert_eq!(beside(&window), Some(Beside::Arrow));
    assert_eq!(changed(&rest, &shot(&mut window)), None, "by the pointer");
    Ok(())
}

/// windows-11 fills a box of its own behind the arrow under the pointer and
/// pressed, 30 wide and 4 from the field's edges, both ways (W-129); without
/// `combo_box.edit_arrow_area` read nothing of it would change.
#[test]
fn windowss_arrow_has_its_box_under_the_pointer() -> TestResult {
    for rtl in [false, true] {
        let mut context = ThemeContext::light();
        if rtl {
            context = context.with_direction(Direction::Rtl);
        }
        let r = native_theme::Theme::preset(Preset::Windows11).resolve(&context);
        let all = names();
        let ours = combo_box(&r, &all, "", &Picked::default(), &Picked::default())?;
        let mut window = Window::new(framed(ours, None), SIZE)?;
        let at = field(&window).ok_or("no field")?;
        let on_arrow = arrow(&window, &r)?;
        let on_text = Point::new(at.center_x(), at.center_y());
        let under = |window: &mut Window<'_>, position: Point| {
            let cursor = mouse::Cursor::Available(position);
            let _ = send(
                window,
                Event::Mouse(mouse::Event::CursorMoved { position }),
                cursor,
            );
            let now = Instant::now();
            for at in [now, now + Duration::from_secs(1)] {
                let _ = window.frame(at, cursor);
            }
            drawn(window, cursor)
        };
        let text = under(&mut window, on_text);
        let want = Rectangle {
            x: if rtl {
                at.x + 4.0
            } else {
                at.x + at.width - 34.0
            },
            y: at.y + 4.0,
            width: 30.0,
            height: at.height - 8.0,
        };
        let hovered = under(&mut window, on_arrow);
        assert_eq!(changed(&text, &hovered), Some(want), "hovered, rtl {rtl}");
        let down = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let _ = send(&mut window, down, mouse::Cursor::Available(on_arrow));
        let pressed = under(&mut window, on_arrow);
        assert_eq!(changed(&text, &pressed), Some(want), "pressed, rtl {rtl}");
        assert!(changed(&hovered, &pressed).is_some(), "rtl {rtl}");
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
