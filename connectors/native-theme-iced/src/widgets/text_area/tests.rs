use iced_core::Point;
use iced_core::keyboard::{self, key::Named};
use iced_core::time::Duration;
use iced_widget::text_editor::{Action, Motion};

use super::*;
use crate::widgets::drop_down::tests::{key_event, not_static_noto_sans};
use crate::widgets::text_field::tests::{
    InputMethodShown, TestResult, Window, assert_between, assert_focus_fades_from_the_hovered_line,
    kde, lined,
};

mod keys;

const SIZE: Size = Size::new(320.0, 120.0);
const ID: &str = "area";

fn area<'a>(
    r: &ResolvedTheme,
    content: &'a Content<iced::Renderer>,
) -> Mapped<Element<'a, (), Theme, iced::Renderer>> {
    Ok(Element::new(
        TextArea::new(r, content)?
            .on_action(|_| ())
            .id(ID)
            .size(14.0)
            .height(Length::Fixed(100.0)),
    ))
}

#[test]
fn the_areas_focus_fade_starts_from_the_hovered_line() -> TestResult {
    let r = lined(|patch, state, part| {
        patch.text_area(native_theme::InputRule::new().states(state).field(part))
    });
    let content = Content::with_text("text");
    assert_focus_fades_from_the_hovered_line(
        area(&r, &content)?,
        SIZE,
        (0, 50),
        Point::new(80.0, 50.0),
        ID,
    )
}

/// How many pixels of `shot`'s first text line, inside the area's
/// padding, are dark: drawn in the light theme's text colour.
fn dark_in_first_line(window: &Window<'_>, shot: &[u8]) -> Result<usize, String> {
    let text = window
        .node
        .bounds()
        .shrink(Padding::new(ICED_EDITOR_PADDING));
    let mut dark = 0;
    for y in (text.y as u32)..((text.y + 16.0) as u32) {
        for x in (text.x as u32)..((text.x + 120.0) as u32) {
            let pixel = window.pixel(shot, 1.0, x, y).ok_or("outside the shot")?;
            if pixel.iter().all(|&c| c < 100) {
                dark += 1;
            }
        }
    }
    Ok(dark)
}

/// Text selected while the area held the focus, then a click elsewhere:
/// iced paints no selection without the focus, and the text is drawn again
/// in the text's colour, not left white on the white field.
#[test]
fn selection_stays_readable_after_click_elsewhere() -> TestResult {
    let r = kde();
    let mut content = Content::with_text("Hello world\nsecond line");
    content.perform(Action::SelectAll);
    let mut window = Window::new(area(&r, &content)?, SIZE)?;
    window.focus(ID);
    window.relayout();
    let _ = window.redraw_at(Instant::now());
    let selected = window.shot(1.0);
    assert_eq!(
        dark_in_first_line(&window, &selected)?,
        0,
        "selected, the text is light on the selection's fill"
    );

    let elsewhere = mouse::Cursor::Available(Point::new(SIZE.width - 1.0, SIZE.height - 1.0));
    let handled = window.event(
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        elsewhere,
    );
    assert!(handled.layout_invalid, "the lost focus asks for a layout");
    window.relayout();
    let _ = window.redraw_at(Instant::now());
    let after = window.shot(1.0);
    assert!(!focused(&window.tree), "the click elsewhere took the focus");
    assert!(
        dark_in_first_line(&window, &after)? > 20,
        "the text is drawn in the text's colour again"
    );
    Ok(())
}

/// The range `selection_of` gives, as line and column pairs, after it is
/// checked to hold the text iced copies.
fn selected(content: &Content<iced::Renderer>) -> Result<[(usize, usize); 2], String> {
    let (from, to) = selection_of(content).ok_or("no range")?;
    assert_eq!(
        text_between(content, from, to),
        content.selection(),
        "the range holds the text iced copies"
    );
    Ok([(from.line, from.column), (to.line, to.column)])
}

/// A double-click at the start of a word repeated along the line: the
/// range is the one cosmic-text selects, from the word start before the
/// caret (cosmic-text 0.15 `selection_bounds`), not the first match of the
/// selected text round the caret.
#[test]
fn a_word_selected_among_repeats_is_cosmic_texts_range() -> TestResult {
    let mut content = Content::<iced::Renderer>::with_text("ab ab ab ab");
    for _ in 0..6 {
        content.perform(Action::Move(Motion::Right));
    }
    content.perform(Action::SelectWord);
    assert_eq!(content.selection().as_deref(), Some("ab ab"));
    assert_eq!(selected(&content)?, [(0, 3), (0, 8)]);
    Ok(())
}

/// A word selection widened by Shift and an arrow: cosmic-text widens both
/// ends to word bounds, so the range runs to the end of the word the caret
/// is in, not from the anchor to the caret.
#[test]
fn a_word_selection_widened_by_a_key_keeps_word_bounds() -> TestResult {
    let mut content = Content::<iced::Renderer>::with_text("ab ab ab ab");
    for _ in 0..6 {
        content.perform(Action::Move(Motion::Right));
    }
    content.perform(Action::SelectWord);
    for _ in 0..3 {
        content.perform(Action::Select(Motion::Right));
    }
    assert_eq!(content.selection().as_deref(), Some("ab ab ab"));
    assert_eq!(selected(&content)?, [(0, 3), (0, 11)]);
    Ok(())
}

/// A line selection widened to the end of the text: whole lines, from the
/// first line's start, not from the anchor's column.
#[test]
fn a_line_selection_widened_is_whole_lines() -> TestResult {
    let mut content = Content::<iced::Renderer>::with_text("one\ntwo\nthree");
    content.perform(Action::Move(Motion::Right));
    content.perform(Action::SelectLine);
    content.perform(Action::Select(Motion::DocumentEnd));
    assert_eq!(content.selection().as_deref(), Some("one\ntwo\nthree"));
    assert_eq!(selected(&content)?, [(0, 0), (2, 5)]);
    Ok(())
}

/// Escape with the focus in the area, its caret at 3 or characters 2 to 7
/// selected: the key goes on to the parent, and the focus, the text, the
/// caret and the selection stay, after one press and after a second, as
/// Qt's text edits leave them (K264).
#[test]
fn escape_leaves_the_area_as_it_is() -> TestResult {
    let r = kde();
    for (what, moves, selects) in [("the caret at 3", 3, 0), ("2 to 7 selected", 2, 5)] {
        let mut content = Content::with_text("hello world\nsecond line");
        for _ in 0..moves {
            content.perform(Action::Move(Motion::Right));
        }
        for _ in 0..selects {
            content.perform(Action::Select(Motion::Right));
        }
        let (text, cursor, selection) = (content.text(), content.cursor(), content.selection());
        let mut window = Window::new(area(&r, &content)?, SIZE)?;
        window.focus(ID);
        assert!(focused(&window.tree), "{what}: precondition");
        for press in 1..=2 {
            let escape = window.event(
                key_event(keyboard::Key::Named(Named::Escape), None, false),
                mouse::Cursor::Unavailable,
            );
            assert!(!escape.captured, "{what}, press {press}: the key goes on");
            assert_eq!(escape.published, 0, "{what}, press {press}: no action");
            assert!(
                focused(&window.tree),
                "{what}, press {press}: the focus stays"
            );
            assert_eq!(content.text(), text, "{what}, press {press}");
            assert_eq!(content.cursor(), cursor, "{what}, press {press}");
            assert_eq!(content.selection(), selection, "{what}, press {press}");
        }
    }
    Ok(())
}

/// A redraw request after the window lost the focus hands iced's area no
/// `Focused`: it stays inactive, and asks for no input method.
#[test]
fn background_window_redraw_keeps_area_inactive() -> TestResult {
    let r = kde();
    let content = Content::with_text("Some text");
    let mut window = Window::new(area(&r, &content)?, SIZE)?;
    window.focus(ID);
    assert_eq!(
        window.redraw_at(Instant::now()).input_method,
        InputMethodShown::Enabled,
        "focused in a focused window, iced asks for the input method"
    );
    let _ = window.event(
        Event::Window(window::Event::Unfocused),
        mouse::Cursor::Unavailable,
    );
    assert_eq!(
        window.redraw_at(Instant::now()).input_method,
        InputMethodShown::Disabled
    );
    Ok(())
}

/// The area's caret by our clock: shown 250 ms after it gained the focus,
/// hidden at 750, shown at 1250, in `colors.caret`, though iced's own clock
/// is restarted before each redraw.
#[test]
fn area_caret_follows_blink_at_given_times() -> TestResult {
    area_caret_at_times(&kde(), &[(250, true), (750, false), (1250, true)])
}

/// Whether the area focused under `r` shows its caret, in `colors.caret`
/// on each of the `caret.width` columns from the text's start (and not on
/// the next), at each of `times` (ms after it gained the focus).
fn area_caret_at_times(r: &ResolvedTheme, times: &[(u64, bool)]) -> TestResult {
    let look = text_look(r)?;
    let content = Content::with_text("");
    let mut window = Window::new(area(r, &content)?, SIZE)?;
    window.focus(ID);
    let changed = state_of::<State>(&window.tree).ok_or("no state")?.changed;
    let text = window
        .node
        .bounds()
        .shrink(Padding::new(ICED_EDITOR_PADDING));
    let (x, y) = (text.x as u32, (text.y + 7.0) as u32);
    let caret = look.caret.into_rgba8();
    let wide = (look.caret_width.round() as u32).max(1);
    for &(ms, shown) in times {
        let _ = window.redraw_at(changed + Duration::from_millis(ms));
        let shot = window.shot(1.0);
        for column in x..x.saturating_add(wide) {
            let pixel = window.pixel(&shot, 1.0, column, y).ok_or("outside")?;
            assert_eq!(
                pixel == [caret[0], caret[1], caret[2]],
                shown,
                "at {ms} ms, column {column}: {pixel:?}"
            );
        }
        let past = window.pixel(&shot, 1.0, x.saturating_add(wide), y);
        assert_ne!(past, Some([caret[0], caret[1], caret[2]]), "at {ms} ms");
    }
    Ok(())
}

/// A blink of 300 ms on and 700 off: hidden at 400 ms, where iced's own
/// (500 on, 500 off) shows it; and a blink of KDE's 500 and 500 that stops
/// after 1000 ms: shown for good at 1750, where iced's hides it.
#[test]
fn area_caret_follows_the_themes_blink_where_iceds_differs() -> TestResult {
    let mut r = kde();
    r.caret.blink_on_ms = Some(300);
    r.caret.blink_off_ms = Some(700);
    area_caret_at_times(&r, &[(100, true), (400, false), (1100, true)])?;
    let mut r = kde();
    r.caret.blink_timeout_ms = Some(1000);
    area_caret_at_times(&r, &[(750, false), (1750, true)])
}

/// A blink of 600 ms on and off with a fade of 300 (GN-33, GN-74): half way
/// between shown and hidden at 450 and 1050 ms. With no fade drawn the
/// caret would be whole at 450 and gone at 1050.
#[test]
fn the_areas_caret_fades_in_and_out() -> TestResult {
    let mut r = kde();
    r.caret.blink_on_ms = Some(600);
    r.caret.blink_off_ms = Some(600);
    r.caret.fade_ms = Some(300);
    let content = Content::with_text("");
    let mut window = Window::new(area(&r, &content)?, SIZE)?;
    window.focus(ID);
    let changed = state_of::<State>(&window.tree).ok_or("no state")?.changed;
    let text = window
        .node
        .bounds()
        .shrink(Padding::new(ICED_EDITOR_PADDING));
    let (x, y) = (text.x as u32, (text.y + 7.0) as u32);
    let mut pixels = Vec::new();
    for ms in [260, 700, 450, 1050] {
        let _ = window.redraw_at(changed + Duration::from_millis(ms));
        let shot = window.shot(1.0);
        pixels.push(window.pixel(&shot, 1.0, x, y).ok_or("outside")?);
    }
    let [shown, hidden, out, back] = pixels[..] else {
        return Err("four frames".into());
    };
    let caret = text_look(&r)?.caret.into_rgba8();
    assert_eq!(shown, [caret[0], caret[1], caret[2]]);
    assert_ne!(hidden, shown);
    assert_between(out, hidden, shown, 0.5, "fading out");
    assert_between(back, hidden, shown, 0.5, "fading in");
    Ok(())
}

/// Whether the area in `window` shows its caret at the start of its text
/// at `at`, in `r`'s `colors.caret`.
fn area_caret_shown(
    window: &mut Window<'_>,
    r: &ResolvedTheme,
    at: Instant,
) -> Result<bool, String> {
    let caret = text_look(r)
        .map_err(|e| format!("{e:?}"))?
        .caret
        .into_rgba8();
    let text = window
        .node
        .bounds()
        .shrink(Padding::new(ICED_EDITOR_PADDING));
    let _ = window.redraw_at(at);
    let shot = window.shot(1.0);
    let pixel = window
        .pixel(&shot, 1.0, text.x as u32, (text.y + 7.0) as u32)
        .ok_or("outside")?;
    Ok(pixel == [caret[0], caret[1], caret[2]])
}

/// `text_area.caret_typing` `ShownAtPress` (kde-breeze, K807): a key's
/// press 600 ms into the blink, in its hidden half, shows the caret, and
/// the blink keeps its phase: shown at 700, hidden at 1050 (where a clock
/// started again at the press would show it) and shown at 1550. Under
/// `Unaffected` (GN-34) the press shows nothing and the phase is kept:
/// hidden at 700, shown at 1050, hidden at 1550. Under no `caret_typing`
/// the press's change starts the blink again: shown at 1050.
#[test]
fn a_key_shows_the_areas_caret_and_its_blink_keeps_its_phase() -> TestResult {
    for (typing, at_700, at_1050, at_1550) in [
        (Some(CaretTyping::ShownAtPress), true, false, Some(true)),
        (Some(CaretTyping::Unaffected), false, true, Some(false)),
        (None, true, true, None),
    ] {
        let mut r = kde();
        r.text_area.caret_typing = typing;
        let content = Content::with_text("");
        let mut window = Window::new(area(&r, &content)?, SIZE)?;
        window.focus(ID);
        let start = Instant::now()
            .checked_sub(Duration::from_millis(600))
            .ok_or("no clock")?;
        state_mut::<State>(&mut window.tree)
            .ok_or("no state")?
            .changed = start;
        let at = |ms| start + Duration::from_millis(ms);
        assert!(
            !area_caret_shown(&mut window, &r, at(650))?,
            "{typing:?}: before"
        );
        let d = keyboard::Key::Character("d".into());
        let _ = window.event(key_event(d, Some("d"), false), mouse::Cursor::Unavailable);
        for (ms, want) in [(700, Some(at_700)), (1050, Some(at_1050)), (1550, at_1550)] {
            if let Some(want) = want {
                assert_eq!(
                    area_caret_shown(&mut window, &r, at(ms))?,
                    want,
                    "{typing:?}: at {ms}"
                );
            }
        }
    }
    Ok(())
}

/// Under `text_area.caret_typing` `Unaffected` a key 600 ms into the blink,
/// in its hidden half, changes nothing of it: hidden at 700, where a press
/// that shows the caret or starts the blink again would show it; a press of
/// the pointer leaves it too, and one after its end starts it again
/// (GN-86.5).
#[test]
fn a_key_and_a_press_leave_the_areas_blink_alone_until_its_end() -> TestResult {
    let mut r = kde();
    r.text_area.caret_typing = Some(CaretTyping::Unaffected);
    r.caret.blink_timeout_ms = Some(10_000);
    let content = Content::with_text("");
    let mut window = Window::new(area(&r, &content)?, SIZE)?;
    window.focus(ID);
    let start = Instant::now()
        .checked_sub(Duration::from_millis(600))
        .ok_or("no clock")?;
    state_mut::<State>(&mut window.tree)
        .ok_or("no state")?
        .changed = start;
    let d = keyboard::Key::Character("d".into());
    let _ = window.event(key_event(d, Some("d"), false), mouse::Cursor::Unavailable);
    let at = |ms| start + Duration::from_millis(ms);
    assert!(!area_caret_shown(&mut window, &r, at(700))?, "at 700");
    assert!(area_caret_shown(&mut window, &r, at(1100))?, "at 1100");

    let over = window.node.bounds().center();
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let _ = window.event(press.clone(), mouse::Cursor::Available(over));
    let state = state_mut::<State>(&mut window.tree).ok_or("no state")?;
    assert_eq!(state.changed, start, "a press leaves the phase");
    let ended = Instant::now()
        .checked_sub(Duration::from_millis(11_000))
        .ok_or("no clock")?;
    state.changed = ended;
    state.typed.clear();
    let _ = window.event(press, mouse::Cursor::Available(over));
    let pressed = state_of::<State>(&window.tree).ok_or("no state")?.changed;
    assert!(pressed > ended, "a press after the end starts it again");
    Ok(())
}

/// Under `RestartsAtPress` (GN-86.7) a letter 600 ms into the area's blink
/// starts it again and holds the caret shown a hidden part longer.
#[test]
fn a_letter_starts_gtks_text_views_blink_again() -> TestResult {
    let mut r = kde();
    r.text_area.caret_typing = Some(CaretTyping::RestartsAtPress);
    let content = Content::with_text("");
    let mut window = Window::new(area(&r, &content)?, SIZE)?;
    window.focus(ID);
    let start = Instant::now()
        .checked_sub(Duration::from_millis(600))
        .ok_or("no clock")?;
    state_mut::<State>(&mut window.tree)
        .ok_or("no state")?
        .changed = start;
    let d = keyboard::Key::Character("d".into());
    let _ = window.event(key_event(d, Some("d"), false), mouse::Cursor::Unavailable);
    let again = state_of::<State>(&window.tree).ok_or("no state")?.changed;
    assert!(again > start);
    for (ms, shown) in [(900, true), (1_050, false), (1_550, true)] {
        let at = again + Duration::from_millis(ms);
        assert_eq!(area_caret_shown(&mut window, &r, at)?, shown, "at {ms}");
    }
    Ok(())
}

/// A read-only area takes no edit, and under kde-breeze's
/// `caret.shown_in_read_only` `false` (K803) draws no caret, where an
/// editable one shows it 250 ms after the focus; with the datum unstated,
/// a read-only area shows it as iced's does.
#[test]
fn a_read_only_area_edits_nothing_and_shows_its_caret_as_stated() -> TestResult {
    for (stated, shown) in [(Some(false), false), (None, true)] {
        let mut r = kde();
        r.caret.shown_in_read_only = stated;
        let content = Content::with_text("");
        let element = Element::new(
            TextArea::new(&r, &content)?
                .on_action(|_| ())
                .read_only()
                .id(ID)
                .size(14.0)
                .height(Length::Fixed(100.0)),
        );
        let mut window = Window::new(element, SIZE)?;
        window.focus(ID);
        let changed = state_of::<State>(&window.tree).ok_or("no state")?.changed;
        let at = changed + Duration::from_millis(250);
        assert_eq!(area_caret_shown(&mut window, &r, at)?, shown, "{stated:?}");
        let d = keyboard::Key::Character("d".into());
        let typed = window.event(key_event(d, Some("d"), false), mouse::Cursor::Unavailable);
        assert_eq!(typed.published, 0, "{stated:?}: no edit");
        let left = keyboard::Key::Named(Named::ArrowRight);
        let moved = window.event(key_event(left, None, false), mouse::Cursor::Unavailable);
        assert_eq!(moved.published, 1, "{stated:?}: a move is sent");
    }
    let r = kde();
    area_caret_at_times(&r, &[(250, true)])
}

/// A caret `caret.width` 2 wide: both columns in `colors.caret`, the next
/// not.
#[test]
fn area_caret_is_as_wide_as_the_theme_states() -> TestResult {
    let mut r = kde();
    r.caret.width = Some(2.0);
    area_caret_at_times(&r, &[(250, true), (750, false)])
}

/// The area's caret fills whole device pixels across, wherever iced lays it
/// between them: `caret.width` 1 is one column at 1, 1.25 and, its half
/// rounded up, two at 1.5 and 2 (K804 at 1 and 2), each in `colors.caret`.
#[test]
fn area_caret_covers_whole_device_columns() -> TestResult {
    let r = kde();
    let caret = text_look(&r)?.caret.into_rgba8();
    for text in ["", "i", "il", "ilt", "iltf", "iltfr"] {
        let mut content = Content::with_text(text);
        content.perform(Action::Move(Motion::End));
        for (scale, columns) in [(1.0, 1), (1.25, 1), (1.5, 2), (2.0, 2)] {
            let what = format!("{text:?} at {scale}");
            let scaled = crate::widgets::window_scale(Some(scale), area(&r, &content)?);
            let mut window = Window::new(scaled, SIZE)?;
            window.focus(ID);
            let now = Instant::now();
            let _ = window.redraw_at(now + Duration::from_millis(1250));
            let shown = window.shot(scale);
            let _ = window.redraw_at(now + Duration::from_millis(1750));
            let hidden = window.shot(scale);
            let y = ((ICED_EDITOR_PADDING + 9.0) * scale) as u32;
            let drawn: Vec<(u32, [u8; 3])> = (0..(SIZE.width * scale) as u32)
                .filter_map(|x| {
                    let [on, off] = [&shown, &hidden].map(|s| window.pixel(s, scale, x, y));
                    (on != off).then_some((x, on?))
                })
                .collect();
            assert_eq!(drawn.len(), columns, "{what}: {drawn:?}");
            for (x, pixel) in drawn {
                assert_eq!(pixel, [caret[0], caret[1], caret[2]], "{what}: column {x}");
            }
        }
    }
    Ok(())
}

/// The caret the area shows: the cursor's byte, its stem's column and top
/// row, and the other pixels the caret's blink changes, from that column
/// and row.
type Caret = (usize, (i32, i32), Vec<(i32, i32)>);

/// A caret's stem, its column and top row, and the other pixels the blink
/// changes, from that column and row.
type CaretPixels = ((i32, i32), Vec<(i32, i32)>);

/// The caret the area shows in `text` with the cursor moved by `moves`
/// under `r`, at scale 1.
fn area_caret_in(r: &ResolvedTheme, text: &str, moves: &[Motion]) -> Result<Caret, String> {
    area_caret_laid(r, text, moves, &[])
}

/// [`area_caret_in`], then each of `steps` after the area is laid out, as
/// where the area's height takes part (a page, the wheel's scroll).
fn area_caret_laid(
    r: &ResolvedTheme,
    text: &str,
    moves: &[Motion],
    steps: &[Action],
) -> Result<Caret, String> {
    let mut content = Content::with_text(text);
    for &motion in moves {
        content.perform(Action::Move(motion));
    }
    for step in steps {
        drop(Window::new(
            area(r, &content).map_err(|e| format!("{e:?}"))?,
            SIZE,
        )?);
        content.perform(step.clone());
    }
    let column = content.cursor().position.column;
    let mut window = Window::new(area(r, &content).map_err(|e| format!("{e:?}"))?, SIZE)?;
    window.focus(ID);
    let changed = state_of::<State>(&window.tree).ok_or("no state")?.changed;
    // A second into the blink, past the focus line's fade.
    let (stem, rest) = caret_shown_at(&mut window, changed + Duration::from_millis(1250))?;
    Ok((column, stem, rest))
}

/// The caret `window`'s area shows at `at`, while the blink shows it, and
/// hides half a second later: its stem's column and top row, and the other
/// pixels the blink changes, from that column and row.
fn caret_shown_at(window: &mut Window<'_>, at: Instant) -> Result<CaretPixels, String> {
    let _ = window.redraw_at(at);
    let shown = window.shot(1.0);
    let _ = window.redraw_at(at + Duration::from_millis(500));
    let hidden = window.shot(1.0);
    let text = window
        .node
        .bounds()
        .shrink(Padding::new(ICED_EDITOR_PADDING));
    // Across the area's padding too, where a caret at a wrapped line's
    // full width stands (K1093).
    let across = window.node.bounds();
    let mut changed = Vec::new();
    for y in (text.y as u32)..((text.y + text.height) as u32) {
        for x in (across.x as u32)..((across.x + across.width) as u32) {
            if window.pixel(&shown, 1.0, x, y) != window.pixel(&hidden, 1.0, x, y) {
                changed.push((x as i32, y as i32));
            }
        }
    }
    let mut columns = std::collections::BTreeMap::<i32, usize>::new();
    for &(x, _) in &changed {
        *columns.entry(x).or_default() += 1;
    }
    let stem = columns
        .iter()
        .max_by_key(|&(_, &rows)| rows)
        .map(|(&x, _)| x)
        .ok_or("no caret drawn")?;
    let top = changed
        .iter()
        .filter(|&&(x, _)| x == stem)
        .map(|&(_, y)| y)
        .min()
        .ok_or("no stem")?;
    let rest = changed
        .iter()
        .filter(|&&(x, _)| x != stem)
        .map(|&(x, y)| (x - stem, y - top))
        .collect();
    Ok(((stem, top), rest))
}

/// `caret.direction_mark` `QtFlag` (kde-breeze, K808) in the area's `abc
/// אבג`: the caret flagged right in `abc ` and before it, left in the
/// Hebrew, K808's pixels at scale 1 (a hollow `>` 2 px beyond the stem,
/// toward the left its mirror); the caret before the Hebrew, at byte 4,
/// stands at the column the logical end takes, past the one at 3. A line
/// of Latin alone has no flag; under no `direction_mark` neither, the end
/// where iced stands it, past the Hebrew: these two only where the face is
/// static Noto Sans Regular.
#[test]
fn an_areas_line_of_both_directions_flags_its_caret_as_k808_reads() -> TestResult {
    let r = kde();
    assert_eq!(
        r.caret.direction_mark,
        Some(native_theme::CaretDirectionMark::QtFlag)
    );
    let text = "abc אבג";
    let right = vec![(1, 1), (2, 2), (1, 3)];
    let left: Vec<(i32, i32)> = right.iter().map(|&(x, y)| (-x, y)).collect();
    let mut stems = std::collections::BTreeMap::new();
    let mut moves = vec![Motion::Home];
    for _ in 0..=text.chars().count() {
        let (column, (stem, _), rest) = area_caret_in(&r, text, &moves)?;
        let way = if column <= 4 { &right } else { &left };
        assert_eq!(&rest, way, "at byte {column}");
        stems.insert(column, stem);
        moves.push(Motion::Right);
    }
    let (end, (stem, _), rest) = area_caret_in(&r, text, &[Motion::DocumentEnd])?;
    assert_eq!((end, &rest), (text.len(), &left), "at the end");
    stems.insert(end, stem);
    let stem = |column: usize| stems.get(&column).copied().ok_or("not reached");
    assert_eq!(stem(4)?, stem(text.len())?, "the boundary and the end");
    assert!(stem(3)? < stem(4)?);

    // An unflagged caret stands where iced reports it, which may be between
    // two pixels, both then changed: in Noto Sans the ends below lie within
    // a few hundredths of a pixel's edge (`abc` ends 23.05 in), in another
    // face they need not (DejaVu Sans: 25.16).
    if let Some(reason) = not_static_noto_sans()? {
        println!("skipped: the carets with no flag: {reason}");
        return Ok(());
    }
    for moves in [[Motion::Home], [Motion::End]] {
        let (_, _, rest) = area_caret_in(&r, "abc", &moves)?;
        assert!(rest.is_empty(), "Latin alone: {rest:?}");
    }
    let mut none = kde();
    none.caret.direction_mark = None;
    let (_, (at_end, _), rest) = area_caret_in(&none, text, &[Motion::DocumentEnd])?;
    assert!(rest.is_empty(), "no mark: {rest:?}");
    assert!(at_end > stem(4)?, "no mark: iced's end");
    Ok(())
}

/// The flag K1031 read at every one of its paragraphs' 40 positions, in a
/// `QTextEdit` 600 wide (one line) and 120 wide (three lines): against
/// the paragraph's direction only where the characters on both sides of
/// the caret are resolved against it, else the paragraph's way, its end
/// the paragraph's way too; a wrapped paragraph flagged as on one line.
/// In both paragraphs the positions whose flag points against the
/// paragraph are 11 to 18 (in and round the two words of the other
/// direction joined by a space) and 31 to 33. Wrapped here 160 wide, on
/// two lines: 120 wide (and 200) cosmic-text lays a line of the area past
/// its text box, where the caret is cut away. A caret after the space a
/// line wraps at stands on the next line (K1093, the test after this).
#[test]
fn a_flag_points_as_k1031_reads_on_one_line_and_wrapped() -> TestResult {
    let r = kde();
    let paragraphs = [
        ("abcd efgh אבגד הוזח ijkl mnop שלום qrst", false),
        ("אבגד הוזח abcd efgh שלום אבגד ijkl הוזח", true),
    ];
    let right = vec![(1, 1), (2, 2), (1, 3)];
    let left: Vec<(i32, i32)> = right.iter().map(|&(x, y)| (-x, y)).collect();
    for (text, rtl) in paragraphs {
        let columns: Vec<usize> = (text.char_indices().map(|(at, _)| at))
            .chain([text.len()])
            .collect();
        assert_eq!(columns.len(), 40, "K1031's 40 positions");
        for width in [600.0, 160.0] {
            let mut tops = Vec::new();
            let mut compared = 0;
            for (position, &column) in columns.iter().enumerate() {
                let mut content = Content::with_text(text);
                content.move_to(text_editor::Cursor {
                    position: Position { line: 0, column },
                    selection: None,
                });
                let mut window = Window::new(
                    area(&r, &content).map_err(|e| format!("{e:?}"))?,
                    Size::new(width, SIZE.height),
                )?;
                window.focus(ID);
                let changed = state_of::<State>(&window.tree).ok_or("no state")?.changed;
                let ((stem, top), rest) =
                    caret_shown_at(&mut window, changed + Duration::from_millis(1250))
                        .map_err(|e| format!("{text:?} {width} wide, position {position}: {e}"))?;
                let against = (11..=18).contains(&position) || (31..=33).contains(&position);
                let want = if against == rtl { &right } else { &left };
                // A flag at a wrapped line's end may be cut at the text
                // box's edge, as the stem is.
                let text_box = window
                    .node
                    .bounds()
                    .shrink(Padding::new(ICED_EDITOR_PADDING));
                let inside =
                    (text_box.x + 3.0..text_box.x + text_box.width - 3.0).contains(&(stem as f32));
                if inside {
                    assert_eq!(&rest, want, "{text:?} {width} wide, position {position}");
                    compared += 1;
                }
                tops.push(top);
            }
            // The caret on the visual line where the text before it ends:
            // in logical order, the first line's positions, then the
            // second's.
            let mut lines = tops.clone();
            lines.dedup();
            let want_lines = if width > 300.0 { 1 } else { 2 };
            assert_eq!(lines.len(), want_lines, "{text:?} {width} wide: {tops:?}");
            // Only the wrapped lines' ends at the edge go uncompared.
            assert!(compared >= 36, "{text:?} {width} wide: {compared} compared");
            assert!(
                tops.windows(2)
                    .all(|pair| matches!(pair, [above, below] if above <= below)),
                "{text:?} {width} wide: {tops:?}"
            );
        }
    }
    Ok(())
}

/// Where the caret after a wrapped space stands at a break of K1093.
#[derive(Clone, Copy, Debug)]
enum AtBreak {
    /// The space takes the next word's direction: at the start of that
    /// word's run, a left-to-right run's left end, a right-to-left one's
    /// right end.
    RunStart,
    /// A left-to-right paragraph, the next word right to left: at the
    /// line's full width.
    FullWidth,
    /// A right-to-left paragraph, the next word left to right: at the
    /// line's right text end.
    RightEnd,
}

/// A break of K1093 that iced lays: its paragraph, the position p after
/// the wrapped space, the narrowest text box width that wraps a line at it
/// with every line inside, p's byte, p + 1's and p - 1's (the space's),
/// where the caret at p stands and its x in the area's text box, the way
/// its flag points, whether the paragraph runs right to left, and the line
/// the break ends: its text ends in the text box, its top and height.
struct LaidBreak {
    text: String,
    position: usize,
    width: f32,
    column: usize,
    next: usize,
    space: usize,
    at: AtBreak,
    x: f32,
    flag_left: bool,
    rtl: bool,
    /// The line before the break: its left and right text ends.
    above: (f32, f32),
    above_top: f32,
    line_height: f32,
}

/// A paragraph's break cosmic-text never lays: its text and position.
type Unlaid = (String, usize);

/// A break wanted: its position, where the caret stands, and whether its
/// flag points left.
type Wanted = (usize, AtBreak, bool);

/// K1093 and K1094's 12 breaks: Q49's six paragraphs (K1031's two first),
/// each laid at the narrowest width that wraps a line at position 15, and
/// at 30, with every line inside the width; and two where the space takes
/// the paragraph's direction and the next word goes against it, a run of
/// two words: those cosmic-text lays, and those it does not (it starts no
/// line with a run against the paragraph, of one word or of more: searched
/// here 60 to 400 wide; 40 to 400 wide in these and three more such
/// paragraphs, read once in iced round 56). The
/// places are in the area's text box, the width
/// wide, where the editor stands a right-to-left line at the box's right
/// end, past where iced's re-laid paragraph stands it.
fn k1093_breaks(r: &ResolvedTheme) -> Result<(Vec<LaidBreak>, Vec<Unlaid>), String> {
    use AtBreak::{FullWidth, RightEnd, RunStart};
    use iced_core::text::{Paragraph as _, Renderer as _};
    use iced_widget::graphics::text::Paragraph as Laid;
    let (a, b, c) = ("אבגד", "הוזח", "שלום");
    let paragraphs: [(String, Vec<Wanted>, bool); 8] = [
        (
            format!("abcd efgh {a} {b} ijkl mnop {c} qrst"),
            vec![(15, RunStart, true), (30, FullWidth, false)],
            false,
        ),
        (
            format!("{a} {b} abcd efgh {c} {a} ijkl {b}"),
            vec![(15, RunStart, false), (30, RightEnd, true)],
            true,
        ),
        (
            format!("abcd {a} {b} {c} {a} {b} {c}"),
            vec![(15, RunStart, true), (30, RunStart, true)],
            false,
        ),
        (
            format!("{a} {b} {c} {a} {b} {c} {a}"),
            vec![(15, RunStart, true), (30, RunStart, true)],
            true,
        ),
        (
            format!("abcd efgh ijkl {a} mnop {b} qrst"),
            vec![(15, FullWidth, false), (30, RunStart, false)],
            false,
        ),
        (
            format!("{a} {b} {c} abcd {a} efgh {b}"),
            vec![(15, RightEnd, true), (30, RunStart, true)],
            true,
        ),
        (
            format!("abcd efgh ijkl {a} {b} qrst"),
            vec![(15, FullWidth, false)],
            false,
        ),
        (
            format!("{a} {b} {c} abcd efgh {a}"),
            vec![(15, RightEnd, true)],
            true,
        ),
    ];
    let probe = Content::with_text("");
    let window = Window::new(area(r, &probe).map_err(|e| format!("{e:?}"))?, SIZE)?;
    let font = window.renderer.default_font();
    let (mut laid_breaks, mut unreproduced) = (Vec::new(), Vec::new());
    for (text, wanted, rtl) in paragraphs {
        let byte = |position: usize| text.char_indices().nth(position).map(|(at, _)| at);
        let lay = |width: f32| {
            Laid::with_text(text::Text {
                content: text.as_str(),
                bounds: Size::new(width, f32::INFINITY),
                size: Pixels(14.0),
                line_height: text::LineHeight::default(),
                font,
                align_x: text::Alignment::Default,
                align_y: alignment::Vertical::Top,
                shaping: text::Shaping::Advanced,
                wrapping: text::Wrapping::default(),
            })
        };
        let starts = |laid: &Laid| -> Vec<usize> {
            (laid.buffer().layout_runs())
                .filter_map(|run| run.glyphs.iter().map(|glyph| glyph.start).min())
                .collect()
        };
        for (position, at, flag_left) in wanted {
            let (Some(column), Some(next), Some(space)) =
                (byte(position), byte(position + 1), byte(position - 1))
            else {
                return Err("no break".into());
            };
            // The narrowest width that wraps a line at the break with every
            // line inside it (narrower, cosmic-text may lay a line past the
            // width, its glyphs out of order).
            let fits = |width: f32| {
                let laid = lay(width);
                starts(&laid).iter().skip(1).any(|&s| s == column)
                    && laid.buffer().layout_runs().all(|run| run.line_w <= width)
            };
            let Some(width) = (60..400)
                .map(|width| width as f32)
                .find(|&width| fits(width))
            else {
                unreproduced.push((text.clone(), position));
                continue;
            };
            let laid = lay(width);
            let runs: Vec<_> = laid.buffer().layout_runs().collect();
            let index = (runs.iter())
                .position(|run| run.glyphs.iter().map(|glyph| glyph.start).min() == Some(column))
                .ok_or("no line")?;
            let run = runs.get(index).ok_or("no line")?;
            let above = (index.checked_sub(1))
                .and_then(|before| runs.get(before))
                .ok_or("no line above")?;
            // iced lays the paragraph again at its widest line, where a
            // right-to-left line stands at the right end; the editor's
            // buffer is the box's width.
            let shift = |run: &iced_widget::graphics::text::cosmic_text::LayoutRun<'_>| {
                if run.rtl {
                    width - laid.buffer().size().0.unwrap_or(width)
                } else {
                    0.0
                }
            };
            let start = (run.glyphs.iter())
                .find(|glyph| glyph.start == column)
                .ok_or("no glyph at the break")?;
            let x = match at {
                RunStart if start.level.is_rtl() => start.x + start.w + shift(run),
                RunStart => start.x + shift(run),
                FullWidth => width,
                RightEnd => {
                    (run.glyphs.iter())
                        .map(|glyph| glyph.x + glyph.w)
                        .fold(0.0, f32::max)
                        + shift(run)
                }
            };
            let ends = (above.glyphs.iter()).fold((f32::INFINITY, 0.0_f32), |(l, r), glyph| {
                (l.min(glyph.x), r.max(glyph.x + glyph.w))
            });
            laid_breaks.push(LaidBreak {
                text: text.clone(),
                position,
                width,
                column,
                next,
                space,
                at,
                x,
                flag_left,
                rtl,
                above: (ends.0 + shift(above), ends.1 + shift(above)),
                above_top: above.line_top,
                line_height: above.line_height,
            });
        }
    }
    Ok((laid_breaks, unreproduced))
}

/// Whether `b`'s paragraph, laid at its width, lies wholly in the text box
/// of an area 100 high ([`area`]), so that the editor scrolls to none of
/// its lines. In another face than Noto Sans one may not (DejaVu Sans: the
/// wholly Hebrew paragraph, laid at 60 for its break at position 30, the
/// narrowest width tried, wraps to the seventh line, 109.2 down in a box
/// 100 high).
fn paragraph_shown(b: &LaidBreak) -> Result<bool, String> {
    let laid = laid_paragraph(b)?;
    let foot = (laid.buffer().layout_runs())
        .map(|run| run.line_top + run.line_height)
        .fold(0.0, f32::max);
    Ok(foot <= 100.0 - 2.0 * ICED_EDITOR_PADDING)
}

/// The caret after the space a line wraps at, K1093 and K1094's 12
/// breaks: Q49's six paragraphs (K1031's two first), each laid at the
/// narrowest width that wraps a line at position 15, and at 30, with every
/// line inside the width. At each break p the caret stands on the next
/// line, where the caret at p + 1 stands and not where p - 1's does; at the
/// start of the next word's run where the space takes that word's
/// direction; its flag K1031's rule (left-to-right paragraphs: Hebrew |
/// Hebrew left, Latin | Hebrew and Hebrew | Latin right; right-to-left
/// ones: Latin | Latin right, the others left; the wholly Hebrew paragraph
/// flagged too). The breaks where the space takes the paragraph's
/// direction and the next word goes against it (K1093's line's full width
/// and right text end) cosmic-text wraps at none of, at any width from 60
/// to 400 with every line inside it: Q49's four, before a one-word run,
/// and two before a run of two words. Where the face is not static Noto
/// Sans Regular, only the breaks of a paragraph the box shows whole
/// ([`paragraph_shown`]), and not the counts.
#[test]
fn a_caret_after_a_wrapped_space_stands_at_the_next_lines_start_as_k1093_reads() -> TestResult {
    let face = not_static_noto_sans()?;
    let r = kde();
    let right = vec![(1, 1), (2, 2), (1, 3)];
    let left: Vec<(i32, i32)> = right.iter().map(|&(x, y)| (-x, y)).collect();
    // The window's width round the text box.
    let probe = Content::with_text("");
    let window = Window::new(area(&r, &probe).map_err(|e| format!("{e:?}"))?, SIZE)?;
    let text_box = (window.node.bounds()).shrink(Padding::new(ICED_EDITOR_PADDING));
    let round = SIZE.width - text_box.width;
    let (laid, unreproduced) = k1093_breaks(&r)?;
    let mut against = 0;
    let mut breaks = 0;
    for b in &laid {
        let (text, position, width) = (&b.text, b.position, b.width);
        if let Some(reason) = &face
            && !paragraph_shown(b)?
        {
            println!("skipped: {text:?} at {width}, past the box: {reason}");
            continue;
        }
        let (column, next, space, at, x, flag_left) =
            (b.column, b.next, b.space, b.at, b.x, b.flag_left);
        if !matches!(at, AtBreak::RunStart) {
            against += 1;
        }
        let mut shown = Vec::new();
        for at in [column, next, space] {
            let mut content = Content::with_text(text);
            content.move_to(text_editor::Cursor {
                position: Position {
                    line: 0,
                    column: at,
                },
                selection: None,
            });
            let mut window = Window::new(
                area(&r, &content).map_err(|e| format!("{e:?}"))?,
                Size::new(width + round, SIZE.height),
            )?;
            window.focus(ID);
            let changed = state_of::<State>(&window.tree).ok_or("no state")?.changed;
            let text_box = (window.node.bounds()).shrink(Padding::new(ICED_EDITOR_PADDING));
            let caret = caret_shown_at(&mut window, changed + Duration::from_millis(1250))
                .map_err(|e| format!("{text:?} byte {at}, {width} wide: {e}"))?;
            shown.push((caret, text_box.x));
        }
        let [
            (((stem, top), rest), box_x),
            (((_, next_top), _), _),
            (((_, space_top), _), _),
        ] = shown.as_slice()
        else {
            return Err("three carets".into());
        };
        // Within the pixel a blended top row may add, on the next line
        // and not on the line the space ends.
        assert!(
            (top - next_top).abs() <= 1 && (top - space_top).abs() > 1,
            "{text:?} position {position}: at {top}, p + 1 at {next_top}, p - 1 at {space_top}"
        );
        assert_eq!(
            *stem,
            (box_x + x).floor() as i32,
            "{text:?} position {position}: {at:?} at {x} of {width}"
        );
        // The flag's rows from its own first: on a line whose top is
        // not on a whole pixel the stem's blended top row lies above
        // the flag's rounded one.
        let first = rest.iter().map(|&(_, y)| y).min().ok_or("no flag")?;
        let flag: Vec<(i32, i32)> = rest.iter().map(|&(x, y)| (x, y - first + 1)).collect();
        let want = if flag_left { &left } else { &right };
        assert_eq!(&flag, want, "{text:?} position {position}: the flag");
        breaks += 1;
    }
    assert_eq!(against, 0, "no full width or right text end laid");
    // Which breaks cosmic-text lays is the face's: Q49's are Noto Sans's.
    if let Some(reason) = &face {
        println!("skipped: the breaks laid and not: {reason}");
        return Ok(());
    }
    assert_eq!(breaks, 8, "K1093's breaks iced lays");
    let unwrapped: Vec<usize> = unreproduced.iter().map(|(_, position)| *position).collect();
    assert_eq!(
        unwrapped,
        [30, 30, 15, 15, 15, 15],
        "the breaks cosmic-text never wraps at, Q49's paragraphs 1, 2, 5 and 6 and the two \
         before a run of two words: {unreproduced:?}"
    );
    Ok(())
}

/// A right-to-left line stands at the right end of an area wider than it,
/// and its flagged caret stands in its text: a wholly Hebrew line (K1094)
/// and K1031's right-to-left paragraph, 400 wide, the caret at every
/// position inside the line between the text's first and last dark
/// columns, not where iced's paragraph laid again at the line's own width
/// would stand it.
#[test]
fn a_right_to_left_lines_flagged_caret_stands_in_its_text() -> TestResult {
    let r = kde();
    let width = 400.0;
    for text in ["שלום עולם", "אבגד הוזח abcd efgh שלום אבגד ijkl הוזח"]
    {
        let columns: Vec<usize> = text.char_indices().map(|(at, _)| at).skip(1).collect();
        let still = Content::with_text(text);
        let mut window = Window::new(
            area(&r, &still).map_err(|e| format!("{e:?}"))?,
            Size::new(width, SIZE.height),
        )?;
        let shot = window.shot(1.0);
        let text_box = (window.node.bounds()).shrink(Padding::new(ICED_EDITOR_PADDING));
        let mut ink = Vec::new();
        for y in (text_box.y as u32)..((text_box.y + 16.0) as u32) {
            for x in (text_box.x as u32)..((text_box.x + text_box.width) as u32) {
                if window
                    .pixel(&shot, 1.0, x, y)
                    .is_some_and(|pixel| pixel.iter().all(|&c| c < 100))
                {
                    ink.push(x as i32);
                }
            }
        }
        let (Some(&first), Some(&last)) = (ink.iter().min(), ink.iter().max()) else {
            return Err(format!("{text:?}: no text drawn").into());
        };
        assert!(
            last as f32 > text_box.x + text_box.width - 4.0 && (last - first) < 300,
            "{text:?}: the line at the box's right end, {first} to {last}"
        );
        for column in columns {
            let mut content = Content::with_text(text);
            content.move_to(text_editor::Cursor {
                position: Position { line: 0, column },
                selection: None,
            });
            let mut window = Window::new(
                area(&r, &content).map_err(|e| format!("{e:?}"))?,
                Size::new(width, SIZE.height),
            )?;
            window.focus(ID);
            let changed = state_of::<State>(&window.tree).ok_or("no state")?.changed;
            let ((stem, _), rest) =
                caret_shown_at(&mut window, changed + Duration::from_millis(1250))?;
            assert!(
                (first - 1..=last + 1).contains(&stem),
                "{text:?} byte {column}: the stem at {stem}, the text {first} to {last}"
            );
            assert!(!rest.is_empty(), "{text:?} byte {column}: flagged");
        }
    }
    Ok(())
}

/// The actions an area sends, in order.
type Sent = Rc<std::cell::RefCell<Vec<Action>>>;

/// [`area`] of `content` under `r`, each action it sends pushed to `sent`.
fn logged<'a>(
    r: &ResolvedTheme,
    content: &'a Content<iced::Renderer>,
    sent: &Sent,
) -> Result<Element<'a, (), Theme, iced::Renderer>, String> {
    logged_high(r, content, sent, 100.0)
}

/// [`logged`], `height` high.
fn logged_high<'a>(
    r: &ResolvedTheme,
    content: &'a Content<iced::Renderer>,
    sent: &Sent,
    height: f32,
) -> Result<Element<'a, (), Theme, iced::Renderer>, String> {
    let sent = Rc::clone(sent);
    Ok(Element::new(
        TextArea::new(r, content)
            .map_err(|e| format!("{e:?}"))?
            .on_action(move |action| sent.borrow_mut().push(action))
            .id(ID)
            .size(14.0)
            .height(Length::Fixed(height)),
    ))
}

/// Performs on `content` every action `sent` holds, as the application
/// does with the messages, and empties it.
fn performed(content: &mut Content<iced::Renderer>, sent: &Sent) {
    for action in sent.take() {
        content.perform(action);
    }
}

/// How much wider the area is than its text box.
fn text_box_room(r: &ResolvedTheme) -> Result<f32, String> {
    let probe = Content::with_text("");
    let window = Window::new(area(r, &probe).map_err(|e| format!("{e:?}"))?, SIZE)?;
    let text_box = (window.node.bounds()).shrink(Padding::new(ICED_EDITOR_PADDING));
    Ok(SIZE.width - text_box.width)
}

/// Where End from inside the word before each of [`k1093_breaks`]'s
/// breaks leaves the caret, in an area of `r`: the byte, for each break.
fn ends_at(r: &ResolvedTheme, breaks: &[LaidBreak]) -> Result<Vec<usize>, String> {
    let mut ends = Vec::new();
    for b in breaks {
        let before = (b.text.char_indices())
            .nth(b.position - 2)
            .map(|(at, _)| at)
            .ok_or("no p - 2")?;
        ends.push(end_from(r, b, before)?);
    }
    Ok(ends)
}

/// Where End from the caret at byte `column` of `b`'s paragraph leaves it,
/// in an area of `r` that lays the paragraph as `b` was laid, the caret
/// shown by a redraw before the key.
fn end_from(r: &ResolvedTheme, b: &LaidBreak, column: usize) -> Result<usize, String> {
    let room = text_box_room(r)?;
    let mut content = Content::with_text(&b.text);
    content.move_to(text_editor::Cursor {
        position: Position { line: 0, column },
        selection: None,
    });
    let sent = Sent::default();
    let mut window = Window::new(
        logged(r, &content, &sent)?,
        Size::new(b.width + room, SIZE.height),
    )?;
    window.focus(ID);
    let _ = window.redraw_at(Instant::now());
    let _ = window.event(
        key_event(keyboard::Key::Named(Named::End), None, false),
        mouse::Cursor::Unavailable,
    );
    drop(window);
    performed(&mut content, &sent);
    Ok(content.cursor().position.column)
}

/// K1147 to K1149 (kde-more.md, Q59a): End stays on
/// the visual line the caret is shown on. From the caret after each of
/// [`k1093_breaks`]'s wrapped spaces, which K1093 shows at the next line's
/// start: on the paragraph's last visual line End goes to the paragraph's
/// end; on any other line, to that line's end before its own wrapped space.
#[test]
fn end_from_after_a_wrapped_space_stays_on_the_shown_line_as_k1147_reads() -> TestResult {
    use iced_core::text::{Paragraph as _, Renderer as _};
    use iced_widget::graphics::text::Paragraph as Laid;
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    assert_eq!(breaks.len(), 8);
    let renderer = crate::widgets::text_field::tests::renderer()?;
    let mut last_lines = 0;
    for b in &breaks {
        let laid = Laid::with_text(text::Text {
            content: b.text.as_str(),
            bounds: Size::new(b.width, f32::INFINITY),
            size: Pixels(14.0),
            line_height: text::LineHeight::default(),
            font: renderer.default_font(),
            align_x: text::Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::default(),
        });
        let runs: Vec<_> = laid.buffer().layout_runs().collect();
        let on = (runs.iter())
            .position(|run| run.glyphs.iter().map(|g| g.start).min() == Some(b.column))
            .ok_or("no line starts after the space")?;
        let want = match runs.get(on + 1) {
            Some(next) => next
                .glyphs
                .iter()
                .map(|g| g.start)
                .min()
                .and_then(|start| start.checked_sub(1))
                .ok_or("no next line's start")?,
            None => {
                last_lines += 1;
                b.text.len()
            }
        };
        assert_eq!(
            end_from(&r, b, b.column)?,
            want,
            "{:?} p {}",
            b.text,
            b.position
        );
    }
    assert!(last_lines > 0, "no break before a last line");
    Ok(())
}

/// Where End leaves the cursor of `b`'s paragraph with the selection
/// `select` makes, in an area of `r` laid as `b` was, `around` it: the
/// first frame, what `around` puts between it and the key, a frame, End,
/// the application performing the actions End sent, then the next redraw
/// request's rounds as iced_winit runs them ([`REDRAW_ROUNDS`]): the area
/// built again and the request handed to it, the application performing
/// the actions it sent; an error where the last round sends any, which
/// iced_winit would not perform before it draws (review 62, minor 3).
fn end_after(
    r: &ResolvedTheme,
    b: &LaidBreak,
    around: Around,
    select: Selected,
) -> Result<Ended, String> {
    let room = text_box_room(r)?;
    let text = format!(
        "{}{}{}",
        "abc\n".repeat(around.above),
        b.text,
        "\nabc".repeat(around.below)
    );
    let mut content = Content::with_text(&text);
    let line = around.above;
    let sent = Sent::default();
    let size = |height: f32| Size::new(b.width + room, height);
    let mut height = around.height;
    let caret = match around.between {
        Between::Nothing => None,
        Between::Caret(at)
        | Between::Wheel(at)
        | Between::LastLineDeleted(at)
        | Between::Taller(at, _) => Some(at),
    };
    match caret {
        Some(position) => content.move_to(text_editor::Cursor {
            position,
            selection: None,
        }),
        None => select.make(&mut content, line),
    }
    let mut window = Window::new(logged_high(r, &content, &sent, height)?, size(height))?;
    window.focus(ID);
    let _ = window.redraw_at(Instant::now());
    if caret.is_some() {
        if let Between::Wheel(_) = around.between {
            let over = mouse::Cursor::Available(window.node.bounds().center());
            let wheel = mouse::Event::WheelScrolled {
                delta: mouse::ScrollDelta::Lines { x: 0.0, y: -0.25 },
            };
            let _ = window.event(Event::Mouse(wheel), over);
            if !(sent.borrow().iter()).any(|action| matches!(action, Action::Scroll { .. })) {
                return Err("the wheel scrolled nothing".into());
            }
        }
        let tree = std::mem::replace(&mut window.tree, Tree::empty());
        drop(window);
        performed(&mut content, &sent);
        if let Between::LastLineDeleted(_) = around.between {
            let last = content.line_count().checked_sub(1).ok_or("no line")?;
            let above = last.checked_sub(1).ok_or("one line")?;
            let end = |index: usize| content.line(index).map(|line| line.text.len());
            let (last_end, above_end) = (end(last).ok_or("no line")?, end(above).ok_or("no line")?);
            content.move_to(text_editor::Cursor {
                position: Position {
                    line: last,
                    column: last_end,
                },
                selection: Some(Position {
                    line: above,
                    column: above_end,
                }),
            });
            content.perform(Action::Edit(text_editor::Edit::Delete));
        }
        if let Between::Taller(_, more) = around.between {
            height += more;
        }
        select.make(&mut content, line);
        window = resumed(r, &content, &sent, height, size(height), tree)?;
        let _ = window.redraw_at(Instant::now());
    }
    if content.selection().is_none() {
        return Err(format!("{:?}: nothing selected", b.text));
    }
    let before = content.cursor().position;
    let _ = window.event(
        key_event(keyboard::Key::Named(Named::End), None, false),
        mouse::Cursor::Unavailable,
    );
    let mut tree = std::mem::replace(&mut window.tree, Tree::empty());
    drop(window);
    performed(&mut content, &sent);
    let first = (content.cursor().position, content.cursor().selection);
    for round in 1..=REDRAW_ROUNDS {
        let mut window = resumed(r, &content, &sent, height, size(height), tree)?;
        let _ = window.redraw_at(Instant::now());
        tree = std::mem::replace(&mut window.tree, Tree::empty());
        drop(window);
        if round == REDRAW_ROUNDS && !sent.borrow().is_empty() {
            return Err(format!("the last round sent {:?}", sent.borrow()));
        }
        performed(&mut content, &sent);
    }
    let last = (content.cursor().position, content.cursor().selection);
    Ok(Ended {
        before,
        first,
        last,
    })
}

/// How many times iced_winit 0.14.1 hands a redraw request to the
/// interface before it draws, while the request publishes messages, the
/// application's update run on them and the interface built again between
/// (`src/lib.rs`, `run_instance`, `RedrawRequested`).
const REDRAW_ROUNDS: usize = 3;

/// An area of `content` under `r`, `height` high, each action it sends
/// pushed to `sent`, in a window `size`, its widgets' state `tree`, as
/// iced's runtime keeps it across the application's update: built, the
/// state put in, diffed and laid out.
fn resumed<'a>(
    r: &ResolvedTheme,
    content: &'a Content<iced::Renderer>,
    sent: &Sent,
    height: f32,
    size: Size,
    tree: Tree,
) -> Result<Window<'a>, String> {
    let mut window = Window::new(logged_high(r, content, sent, height)?, size)?;
    window.tree = tree;
    window.rebuild(logged_high(r, content, sent, height)?);
    Ok(window)
}

/// Where [`end_after`] left the cursor.
#[derive(Debug)]
struct Ended {
    /// The cursor before End.
    before: Position,
    /// The cursor and the selection's anchor after End's own actions.
    first: (Position, Option<Position>),
    /// The same after the next redraw request's rounds too
    /// ([`REDRAW_ROUNDS`]), before anything is drawn.
    last: (Position, Option<Position>),
}

/// How [`end_after`] lays a break's paragraph and reaches End.
#[derive(Clone, Copy, Debug)]
struct Around {
    /// Lines `abc` above the paragraph and below it.
    above: usize,
    below: usize,
    /// The area's height.
    height: f32,
    between: Between,
}

impl Around {
    /// The paragraph alone, 100 high, the selection made before the first
    /// frame.
    const ALONE: Self = Self {
        above: 0,
        below: 0,
        height: 100.0,
        between: Between::Nothing,
    };
}

/// What comes between [`end_after`]'s first frame and the selection.
#[derive(Clone, Copy, Debug)]
enum Between {
    /// Nothing: the selection made before the first frame.
    Nothing,
    /// The caret at this place in the first frame.
    Caret(Position),
    /// As `Caret`, then the wheel turned a line down over the area.
    Wheel(Position),
    /// As `Caret`, then the text's last line deleted by the application.
    LastLineDeleted(Position),
    /// As `Caret`, then the area this much higher.
    Taller(Position, f32),
}

/// A selection for [`end_after`], on the paragraph's line but where it
/// says.
#[derive(Clone)]
enum Selected {
    /// The caret at this byte, then the action.
    By(usize, Action),
    /// The anchor's byte and the cursor's.
    Set(usize, usize),
    /// The anchor's place and the cursor's.
    Across(Position, Position),
}

impl Selected {
    /// The selection made in `content`, the paragraph its line `line`.
    fn make(&self, content: &mut Content<iced::Renderer>, line: usize) {
        let at = |column: usize| Position { line, column };
        let (position, selection) = match self {
            Self::By(column, action) => {
                content.move_to(text_editor::Cursor {
                    position: at(*column),
                    selection: None,
                });
                content.perform(action.clone());
                return;
            }
            Self::Set(anchor, cursor) => (at(*cursor), at(*anchor)),
            Self::Across(anchor, cursor) => (*cursor, *anchor),
        };
        content.move_to(text_editor::Cursor {
            position,
            selection: Some(selection),
        });
    }
}

/// `b`'s paragraph laid as the area lays it.
fn laid_paragraph(b: &LaidBreak) -> Result<iced_widget::graphics::text::Paragraph, String> {
    use iced_core::text::{Paragraph as _, Renderer as _};
    use iced_widget::graphics::text::Paragraph as Laid;
    let renderer = crate::widgets::text_field::tests::renderer()?;
    Ok(Laid::with_text(text::Text {
        content: b.text.as_str(),
        bounds: Size::new(b.width, f32::INFINITY),
        size: Pixels(14.0),
        line_height: text::LineHeight::default(),
        font: renderer.default_font(),
        align_x: text::Alignment::Default,
        align_y: alignment::Vertical::Top,
        shaping: text::Shaping::Advanced,
        wrapping: text::Wrapping::default(),
    }))
}

/// Whether iced highlights any of the bytes between `a` and `b` of the
/// paragraph of `of` ([`first_highlighted`]).
fn highlights(of: &LaidBreak, a: usize, b: usize) -> Result<bool, String> {
    let laid = laid_paragraph(of)?;
    let runs = visual_lines(&laid).ok_or("no runs")?;
    Ok(first_highlighted(&runs, a.min(b), a.max(b)).is_some())
}

/// Where K1147 and K1148's rule puts End from the cursor at byte `column`
/// of `b`'s paragraph, as K1162 reads it with a selection: on
/// the visual line whose first character stands at or before the cursor
/// (after a wrapped space, the next line's start), that line's last place
/// before the next line's start, or on the last line the paragraph's end.
fn qt_end_from(b: &LaidBreak, column: usize) -> Result<usize, String> {
    let laid = laid_paragraph(b)?;
    let starts: Vec<usize> = (laid.buffer().layout_runs())
        .map(|run| run.glyphs.iter().map(|g| g.start).min().ok_or("no glyph"))
        .collect::<Result<_, _>>()?;
    let on = starts
        .iter()
        .rposition(|start| *start <= column)
        .ok_or("no line")?;
    Ok(match starts.get(on + 1) {
        Some(next) => next.checked_sub(1).ok_or("no next line's start")?,
        None => b.text.len(),
    })
}

/// The box, in the text box, of the glyphs of `b`'s paragraph that start
/// in the bytes `lo..hi`, laid as the area lays it; `None` where none does.
fn glyphs_box(b: &LaidBreak, lo: usize, hi: usize) -> Result<Option<Rectangle>, String> {
    let laid = laid_paragraph(b)?;
    let shift = b.width - laid.buffer().size().0.unwrap_or(b.width);
    let mut found: Option<Rectangle> = None;
    for run in laid.buffer().layout_runs() {
        let dx = if run.rtl { shift } else { 0.0 };
        for glyph in (run.glyphs.iter()).filter(|glyph| lo <= glyph.start && glyph.start < hi) {
            let rect = Rectangle {
                x: glyph.x + dx,
                y: run.line_top,
                width: glyph.w,
                height: run.line_height,
            };
            found = Some(found.map_or(rect, |found| found.union(&rect)));
        }
    }
    Ok(found)
}

/// Review 61 S4: the highlighter lays the text again from the first line
/// whose colouring changed, not from the first line. After 50 lines laid
/// under a selection from line 10 to line 12, the selection grown to line
/// 13 lays it again from line 12 (whose end moved); the same settings lay
/// nothing again; the selection's start moved on line 10 from line 10; a
/// changed colour from line 0; and a selection moved wholly below the laid
/// lines from where it was.
#[test]
fn the_highlighter_lays_the_text_again_from_the_first_changed_line() {
    use iced_core::text::Highlighter as _;
    let at = |line: usize, column: usize| Position { line, column };
    let settings = |range: Option<(Position, Position)>, selected: Color| Settings {
        text: Ink::Selected(Color::BLACK),
        selected,
        range,
        filled: Vec::new(),
    };
    let white = Color::WHITE;
    let from = settings(Some((at(10, 2), at(12, 3))), white);
    for (to, want) in [
        (settings(Some((at(10, 2), at(13, 1))), white), 12),
        (from.clone(), 50),
        (settings(Some((at(10, 1), at(12, 3))), white), 10),
        (settings(Some((at(10, 2), at(12, 3))), Color::BLACK), 0),
        (settings(Some((at(60, 0), at(61, 0))), white), 10),
        (settings(None, white), 10),
    ] {
        let mut paint = Paint::new(&from);
        for _ in 0..50 {
            let _ = paint.highlight_line("abc").count();
        }
        assert_eq!(paint.current_line(), 50);
        paint.update(&to);
        assert_eq!(paint.current_line(), want, "{:?}", to.range);
    }
    // Review 62 S1: under a selection from line 10 to line 14, the bytes
    // iced fills on middle line 12 changed (the area laid at another
    // width) lay it again from line 12.
    let filled = |bytes: Range<usize>| Settings {
        filled: vec![(12, vec![bytes])],
        ..settings(Some((at(10, 2), at(14, 3))), white)
    };
    let mut paint = Paint::new(&filled(0..4));
    for _ in 0..50 {
        let _ = paint.highlight_line("abc").count();
    }
    paint.update(&filled(0..2));
    assert_eq!(paint.current_line(), 12, "a middle line's filled bytes");
}

/// Review 61 S3: a selected part of a right-to-left run that ends its
/// visual line, which iced fills nothing under (the limits row on iced's
/// highlight), keeps the text's colour, not the selected text's, which
/// under kde-breeze light is white on the white field: at all eight of
/// [`k1093_breaks`]'s breaks, each short selection ([`short_selections`])
/// iced highlights none of that holds a glyph, the area focused, shows dark
/// pixels in that glyph's box.
#[test]
fn selected_text_iced_fills_nothing_under_keeps_the_texts_colour() -> TestResult {
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    assert_eq!(breaks.len(), 8);
    let room = text_box_room(&r)?;
    let mut tried = 0;
    for b in &breaks {
        for (anchor, cursor, what) in short_selections(b)? {
            if highlights(b, anchor, cursor)? {
                continue;
            }
            let Some(glyphs) = glyphs_box(b, anchor.min(cursor), anchor.max(cursor))? else {
                continue;
            };
            tried += 1;
            let mut content = Content::with_text(&b.text);
            Selected::Set(anchor, cursor).make(&mut content, 0);
            let mut window = Window::new(
                area(&r, &content).map_err(|e| format!("{e:?}"))?,
                Size::new(b.width + room, SIZE.height),
            )?;
            window.focus(ID);
            window.relayout();
            let _ = window.redraw_at(Instant::now());
            let shot = window.shot(1.0);
            let text = (window.node.bounds()).shrink(Padding::new(ICED_EDITOR_PADDING));
            let mut dark = 0;
            for y in ((text.y + glyphs.y) as u32)..((text.y + glyphs.y + glyphs.height) as u32) {
                for x in ((text.x + glyphs.x) as u32)..((text.x + glyphs.x + glyphs.width) as u32) {
                    let pixel = window.pixel(&shot, 1.0, x, y).ok_or("outside the shot")?;
                    if pixel.iter().all(|&c| c < 100) {
                        dark += 1;
                    }
                }
            }
            assert!(
                dark > 0,
                "{:?} p {}, {what}: {glyphs:?}",
                b.text,
                b.position
            );
        }
    }
    assert!(
        tried > 0,
        "no selection iced fills nothing under holds a glyph"
    );
    Ok(())
}

/// Review 62 S1: a selection across three paragraphs whose middle one, left
/// to right, holds a right-to-left run that wraps onto a visual line of
/// its own, which iced fills nothing under (its leftmost glyph, the run's
/// glyphs standing in visual order, starts after its rightmost one ends):
/// that line's text keeps the text's colour, not the selected text's,
/// which under kde-breeze light is white on the white field. The width is
/// the first from 60 that lays such a line.
#[test]
fn a_selected_middle_paragraphs_line_iced_fills_nothing_under_keeps_the_texts_colour() -> TestResult
{
    use iced_core::text::{Paragraph as _, Renderer as _};
    use iced_widget::graphics::text::Paragraph as Laid;
    let r = kde();
    let (a, b, c) = ("אבגד", "הוזח", "שלום");
    let middle = format!("abcd {a} {b} {c} {a} {b} {c} {a} {b} {c} efgh");
    let renderer = crate::widgets::text_field::tests::renderer()?;
    let lay = |width: f32| {
        Laid::with_text(text::Text {
            content: middle.as_str(),
            bounds: Size::new(width, f32::INFINITY),
            size: Pixels(14.0),
            line_height: text::LineHeight::default(),
            font: renderer.default_font(),
            align_x: text::Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::default(),
        })
    };
    // The visual line iced fills nothing of, its box in the paragraph.
    let unfilled = |laid: &Laid| {
        (laid.buffer().layout_runs()).find_map(|run| {
            let (first, last) = (run.glyphs.first()?, run.glyphs.last()?);
            (first.start >= last.end).then(|| Rectangle {
                x: run.glyphs.iter().map(|g| g.x).fold(f32::INFINITY, f32::min),
                y: run.line_top,
                width: run.line_w,
                height: run.line_height,
            })
        })
    };
    let (width, line) = (60..300)
        .map(|width| width as f32)
        .find_map(|width| unfilled(&lay(width)).map(|line| (width, line)))
        .ok_or("no width lays a line iced fills nothing under")?;
    let room = text_box_room(&r)?;
    let mut content = Content::with_text(&format!("abc\n{middle}\nabc"));
    content.move_to(text_editor::Cursor {
        position: Position { line: 2, column: 1 },
        selection: Some(Position { line: 0, column: 1 }),
    });
    let sent = Sent::default();
    let mut window = Window::new(
        logged_high(&r, &content, &sent, 400.0)?,
        Size::new(width + room, 420.0),
    )?;
    window.focus(ID);
    window.relayout();
    let _ = window.redraw_at(Instant::now());
    let shot = window.shot(1.0);
    let text = (window.node.bounds()).shrink(Padding::new(ICED_EDITOR_PADDING));
    if text.height < line.y + 2.0 * line.height {
        return Err(format!("the line below the box at width {width}").into());
    }
    // The first paragraph's one visual line above it.
    let top = text.y + line.height + line.y;
    let mut dark = 0;
    for y in (top as u32)..((top + line.height) as u32) {
        for x in ((text.x + line.x) as u32)..((text.x + line.x + line.width) as u32) {
            let pixel = window.pixel(&shot, 1.0, x, y).ok_or("outside the shot")?;
            if pixel.iter().all(|&c| c < 100) {
                dark += 1;
            }
        }
    }
    assert!(dark > 0, "width {width}: {line:?}");
    Ok(())
}

/// Review 63 minor 3: a layout that changes none of a selected middle
/// line's text, its selected bytes, the size, the line height and the width
/// lays the line no more: the bytes iced fills that the last layout kept for
/// it are taken as kept (a stand-in planted there survives the next
/// layout).
#[test]
fn a_layout_that_changes_nothing_lays_no_selected_middle_line_again() -> TestResult {
    let r = kde();
    let middle = "abcd אבגד הוזח efgh".to_owned();
    let mut content = Content::with_text(&format!("abc\n{middle}\nabc"));
    content.move_to(text_editor::Cursor {
        position: Position { line: 2, column: 1 },
        selection: Some(Position { line: 0, column: 1 }),
    });
    let sent = Sent::default();
    let mut window = Window::new(
        logged_high(&r, &content, &sent, 200.0)?,
        Size::new(300.0, 220.0),
    )?;
    window.focus(ID);
    window.relayout();
    let key = (1, middle.clone(), 0, middle.len());
    let kept = |window: &Window<'_>| {
        state_of::<State>(&window.tree).map(|state| state.filled.lines.get(&key).cloned())
    };
    assert!(
        kept(&window).flatten().is_some(),
        "the middle line laid and kept"
    );
    let planted = std::iter::once(0..1).collect::<Vec<_>>();
    if let Some(state) = state_mut::<State>(&mut window.tree) {
        state.filled.lines.insert(key.clone(), planted.clone());
    }
    window.relayout();
    assert_eq!(kept(&window), Some(Some(planted)), "laid no more");
    Ok(())
}

/// K1158 to K1162: End with a selection goes as from a caret at the cursor
/// alone, under K1147 and K1148's rule from the visual line Qt shows the
/// cursor on, the anchor playing no part, and drops the
/// selection; under kde-breeze's `caret.direction_mark` `QtFlag`, which
/// states the rule for End, at all eight of [`k1093_breaks`]'s breaks,
/// each selection made before the area's first frame, collapsed to its
/// cursor by End itself and taken to Qt's place by the next redraw
/// request's press, before anything is drawn: the cursor at p, shown at the
/// next line's start, from the paragraph's start; the whole paragraph,
/// Qt's triple click, and iced's `Select(DocumentEnd)` from its start; the
/// short ones ([`short_selections`]), those iced highlights none of (a
/// right-to-left run that ends its visual line, the wrapped space alone)
/// too; the cursor at p on the line after `abc` from that line's second
/// place, another line, as after Shift+Down. A theme stating no mark leaves
/// End to iced, which goes elsewhere at some. From a line a triple click
/// chose (iced's `SelectLine`), not moved on, its anchor at its cursor, End
/// goes to the paragraph's end at once and drops the selection, as Qt's
/// from its triple click's paragraph (K1160; review 62 S4), where iced's
/// own End goes elsewhere at some.
#[test]
fn end_with_a_selection_goes_from_the_cursor_as_k1162_reads() -> TestResult {
    use Selected::{Across, By, Set};
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    assert_eq!(breaks.len(), 8);
    let mut none = kde();
    none.caret.direction_mark = None;
    let alone = Around::ALONE;
    let at = |line: usize, column: usize| Position { line, column };
    let (mut iced_differs, mut triple_differs, mut unhighlighted) = (false, false, 0);
    for b in &breaks {
        let len = b.text.len();
        let long = [
            (Set(0, b.column), "p from 0"),
            (Set(0, len), "the paragraph"),
            (
                By(0, Action::Select(Motion::DocumentEnd)),
                "Select(DocumentEnd)",
            ),
        ];
        for (select, what) in long {
            let ended = end_after(&r, b, alone, select.clone())?;
            let want = (at(0, qt_end_from(b, ended.before.column)?), None);
            let case = format!("{:?} p {}, {what}, {ended:?}", b.text, b.position);
            assert_eq!(ended.first, (ended.before, None), "{case}");
            assert_eq!(ended.last, want, "{case}");
            let own = end_after(&none, b, alone, select)?;
            iced_differs |= own.first != want;
        }
        for (anchor, cursor, what) in short_selections(b)? {
            let ended = end_after(&r, b, alone, Set(anchor, cursor))?;
            let want = (at(0, qt_end_from(b, cursor)?), None);
            let case = format!("{:?} p {}, {what}, {ended:?}", b.text, b.position);
            if !highlights(b, anchor, cursor)? {
                unhighlighted += 1;
            }
            assert_eq!(ended.first, (at(0, cursor), None), "{case}");
            assert_eq!(ended.last, want, "{case}");
        }
        let triple = By(b.column, Action::SelectLine);
        let ended = end_after(&r, b, alone, triple.clone())?;
        let paragraph_end = (at(0, len), None);
        assert_eq!(
            (ended.first, ended.last),
            (paragraph_end, paragraph_end),
            "{:?} p {}, SelectLine",
            b.text,
            b.position
        );
        let own = end_after(&none, b, alone, triple)?;
        triple_differs |= own.last != paragraph_end;
        let earlier = Around { above: 1, ..alone };
        let ended = end_after(&r, b, earlier, Across(at(0, 1), at(1, b.column)))?;
        let want = (at(1, qt_end_from(b, b.column)?), None);
        assert_eq!(
            (ended.first, ended.last),
            ((at(1, b.column), None), want),
            "{:?} p {}, from line 0",
            b.text,
            b.position
        );
    }
    assert!(
        iced_differs,
        "iced's own End goes where Qt's does throughout"
    );
    assert!(
        triple_differs,
        "iced's own End from a chosen paragraph goes to its end throughout"
    );
    assert!(unhighlighted > 0, "every short selection highlighted");
    Ok(())
}

/// The short selections End is tried with, each the anchor's byte, the
/// cursor's and a name: the line p starts (`LineUnderCursor`); the cursor
/// at p from p - 2 and from p + 1, at p - 1 from p + 1, at p - 2 from
/// p - 1, at p from p - 1, at p - 1 from p.
fn short_selections(b: &LaidBreak) -> Result<[(usize, usize, &'static str); 7], String> {
    let before = (b.text.char_indices())
        .nth(b.position - 2)
        .map(|(at, _)| at)
        .ok_or("no p - 2")?;
    let line_end = qt_end_from(b, b.column)?;
    Ok([
        (b.column, line_end, "the line p starts"),
        (before, b.column, "p from p - 2"),
        (b.next, b.column, "p from p + 1"),
        (b.next, b.space, "p - 1 from p + 1"),
        (b.space, before, "p - 2 from p - 1"),
        (b.space, b.column, "p from p - 1"),
        (b.column, b.space, "p - 1 from p"),
    ])
}

/// End with a selection in a scrolled box, under kde-breeze's `QtFlag`, at
/// all eight of [`k1093_breaks`]'s breaks, in a box 200 high: each short
/// selection ([`short_selections`]) iced highlights none of, under 12 lines
/// `abc` with 12 more below, the caret on the third line below it in the
/// frame before, the box scrolled to that line; and the cursor at p on that
/// paragraph from the second place of the first of the 12 lines `abc`
/// above it, 3 below it, the caret on the last in the frame before, the
/// highlight's start above the box (review 60 S2). End collapses the
/// selection to its cursor and the next redraw request's press takes it
/// where Qt's goes.
#[test]
fn end_with_a_selection_goes_where_qt_goes_in_a_scrolled_box() -> TestResult {
    use Selected::{Across, Set};
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    assert_eq!(breaks.len(), 8);
    let at = |line: usize, column: usize| Position { line, column };
    let mut unhighlighted = 0;
    for b in &breaks {
        for (anchor, cursor, what) in short_selections(b)? {
            if highlights(b, anchor, cursor)? {
                continue;
            }
            unhighlighted += 1;
            let around = Around {
                above: 12,
                below: 12,
                height: 200.0,
                between: Between::Caret(at(15, 1)),
            };
            let ended = end_after(&r, b, around, Set(anchor, cursor))?;
            let case = format!(
                "{:?} p {}, {what}, {around:?}, {ended:?}",
                b.text, b.position
            );
            assert_eq!(ended.first, (at(12, cursor), None), "{case}");
            assert_eq!(
                ended.last,
                (at(12, qt_end_from(b, cursor)?), None),
                "{case}"
            );
        }
        let above = Around {
            above: 12,
            below: 3,
            height: 200.0,
            between: Between::Caret(at(15, 1)),
        };
        let ended = end_after(&r, b, above, Across(at(0, 1), at(12, b.column)))?;
        let want = (at(12, qt_end_from(b, b.column)?), None);
        let case = format!("{:?} p {}, from line 0, {ended:?}", b.text, b.position);
        assert_eq!(ended.first, (at(12, b.column), None), "{case}");
        assert_eq!(ended.last, want, "{case}");
    }
    assert!(unhighlighted > 0, "every short selection highlighted");
    Ok(())
}

/// End with a short selection iced highlights none of
/// ([`short_selections`]) after iced's editor scrolled or its text changed
/// since the frame of the caret, under kde-breeze's `QtFlag`, at all eight
/// of [`k1093_breaks`]'s breaks: after the wheel turned a line down (the
/// paragraph under 12 lines `abc`, 12 more below, the caret at the anchor);
/// after the caret on the first of 3 lines `abc` above the paragraph, the
/// selection's cursor a line the box did not show; after the last of the
/// paragraph and one line `abc` below it, 4 above, the caret on it, was
/// deleted; and after the box, the caret at the paragraph's end under 4
/// lines `abc`, grew 20 higher. In each, End collapses the selection to its
/// cursor and the next redraw request's press takes it where Qt's goes.
#[test]
fn end_goes_where_qt_goes_after_the_editor_scrolled_or_its_text_changed() -> TestResult {
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    assert_eq!(breaks.len(), 8);
    let at = |line: usize, column: usize| Position { line, column };
    let mut tried = 0;
    for b in &breaks {
        for (anchor, cursor, what) in short_selections(b)? {
            if highlights(b, anchor, cursor)? {
                continue;
            }
            let ways = [
                Around {
                    above: 12,
                    below: 12,
                    between: Between::Wheel(at(12, anchor)),
                    ..Around::ALONE
                },
                Around {
                    above: 3,
                    between: Between::Caret(at(0, 1)),
                    ..Around::ALONE
                },
                Around {
                    above: 4,
                    below: 1,
                    between: Between::LastLineDeleted(at(5, 1)),
                    ..Around::ALONE
                },
                Around {
                    above: 4,
                    between: Between::Taller(at(4, b.text.len()), 20.0),
                    ..Around::ALONE
                },
            ];
            for around in ways {
                tried += 1;
                let ended = end_after(&r, b, around, Selected::Set(anchor, cursor))?;
                let case = format!(
                    "{:?} p {}, {what}, {around:?}, {ended:?}",
                    b.text, b.position
                );
                assert_eq!(ended.first, (at(around.above, cursor), None), "{case}");
                assert_eq!(
                    ended.last,
                    (at(around.above, qt_end_from(b, cursor)?), None),
                    "{case}"
                );
            }
        }
    }
    assert!(tried > 0, "every short selection highlighted");
    Ok(())
}

/// What stands on the paragraph before End in [`end_off_the_box`]: the
/// caret at this byte, or a selection, its anchor's byte and its cursor's.
#[derive(Clone, Copy, Debug)]
enum OffBefore {
    Caret(usize),
    Selection(usize, usize),
}

/// The cursor and the selection's anchor [`end_off_the_box`] gives, the
/// caret's top and the text box's height.
type EndedOff = ((Position, Option<Position>), f32, f32);

/// A turn of the wheel before End in [`end_off_the_box`]: by `y` lines
/// (`ScrollDelta::Lines`), with a frame after it, or where `with_end`, in
/// the same batch of events as End, the application performing neither
/// before End (iced_winit 0.14.1 `src/lib.rs`, `run_instance`,
/// `AboutToWait`; review 62 minor 1).
#[derive(Clone, Copy, Debug)]
struct Turn {
    y: f32,
    with_end: bool,
}

impl Turn {
    /// A turn with a frame after it.
    const fn framed(y: f32) -> Self {
        Self { y, with_end: false }
    }
}

/// Where End leaves the cursor of `b`'s paragraph under 12 lines `abc`, 12
/// more below, in an area 100 high laid as `b` was, from `before`, made
/// before the first frame, which scrolls the box to the cursor; then, where
/// `wheel` is `Some`, the wheel turned over the area by that much (the `y`
/// of `ScrollDelta::Lines`) and a frame; then End and the next redraw
/// request's rounds ([`REDRAW_ROUNDS`]), the application performing the
/// actions after each but the last, which must send none: the cursor and
/// the selection's anchor, the top of the caret iced reported at the frame
/// before End from the text box's, and the text box's height.
fn end_off_the_box(
    r: &ResolvedTheme,
    b: &LaidBreak,
    before: OffBefore,
    wheel: Option<Turn>,
) -> Result<EndedOff, String> {
    let room = text_box_room(r)?;
    let text = format!("{}{}{}", "abc\n".repeat(12), b.text, "\nabc".repeat(12));
    let mut content = Content::with_text(&text);
    let at = |column: usize| Position { line: 12, column };
    let (position, selection) = match before {
        OffBefore::Caret(column) => (at(column), None),
        OffBefore::Selection(anchor, cursor) => (at(cursor), Some(at(anchor))),
    };
    content.move_to(text_editor::Cursor {
        position,
        selection,
    });
    let sent = Sent::default();
    let height = 100.0;
    let size = Size::new(b.width + room, height);
    let mut window = Window::new(logged_high(r, &content, &sent, height)?, size)?;
    window.focus(ID);
    let _ = window.redraw_at(Instant::now());
    if let Some(turn) = wheel {
        let over = mouse::Cursor::Available(window.node.bounds().center());
        let wheel = mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Lines { x: 0.0, y: turn.y },
        };
        let _ = window.event(Event::Mouse(wheel), over);
        if !turn.with_end {
            let tree = std::mem::replace(&mut window.tree, Tree::empty());
            drop(window);
            performed(&mut content, &sent);
            window = resumed(r, &content, &sent, height, size, tree)?;
            let _ = window.redraw_at(Instant::now());
        }
    }
    let text_box = (window.node.bounds()).shrink(Padding::new(ICED_EDITOR_PADDING));
    let caret = state_of::<State>(&window.tree)
        .and_then(|state| state.caret_at)
        .ok_or("no caret reported")?;
    let _ = window.event(
        key_event(keyboard::Key::Named(Named::End), None, false),
        mouse::Cursor::Unavailable,
    );
    for _ in 0..REDRAW_ROUNDS {
        let tree = std::mem::replace(&mut window.tree, Tree::empty());
        drop(window);
        performed(&mut content, &sent);
        window = resumed(r, &content, &sent, height, size, tree)?;
        let _ = window.redraw_at(Instant::now());
    }
    drop(window);
    if !sent.borrow().is_empty() {
        return Err(format!("the last round sent {:?}", sent.borrow()));
    }
    let cursor = content.cursor();
    Ok((
        (cursor.position, cursor.selection),
        caret.y - text_box.y,
        text_box.height,
    ))
}

/// End from a caret whose place under Qt's rule lies off the box (round
/// 61's open item), at all eight of [`k1093_breaks`]'s breaks, under
/// kde-breeze's `QtFlag`: the caret at p, on the paragraph under 12 lines
/// `abc` with 12 more below, in a box 100 high, where the first frame,
/// scrolling the box to the cursor, puts the paragraph's first visual line
/// at the box's bottom (cosmic-text finds no glyph that ends at p for the
/// cursor leaning back) and the line p starts, on which K1093 shows the
/// caret, below it; and after the wheel turned 12 lines down, the paragraph
/// wholly above the box. End goes where Qt's does (K1147), below the box
/// at once, above it at the frame after the editor scrolled to it; and so
/// too where the wheel turned in the same batch of events as End, the
/// caret of the frame before then no longer where it stood (review 62
/// minor 1).
#[test]
fn end_from_a_caret_goes_where_qt_goes_from_a_line_off_the_box() -> TestResult {
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    assert_eq!(breaks.len(), 8);
    for b in &breaks {
        let want = (
            Position {
                line: 12,
                column: qt_end_from(b, b.column)?,
            },
            None,
        );
        let case = format!("{:?} p {}", b.text, b.position);
        let (ended, caret, height) = end_off_the_box(&r, b, OffBefore::Caret(b.column), None)?;
        assert!(
            caret > height - b.line_height - 0.5,
            "{case}: the caret at {caret} in a box {height} high"
        );
        assert_eq!(ended, want, "{case}, below the box");
        let turn = Turn::framed(-3.0);
        let (ended, caret, _) = end_off_the_box(&r, b, OffBefore::Caret(b.column), Some(turn))?;
        assert!(
            caret + 2.0 * b.line_height < 0.5,
            "{case}: the caret at {caret}"
        );
        assert_eq!(ended, want, "{case}, above the box");
        let turn = Turn {
            with_end: true,
            ..turn
        };
        let (ended, _, _) = end_off_the_box(&r, b, OffBefore::Caret(b.column), Some(turn))?;
        assert_eq!(ended, want, "{case}, the wheel in End's batch");
    }
    Ok(())
}

/// End with a selection whose cursor's line the box no longer shows at all
/// (round 61's open item: End's second step pressed nothing there), at all
/// eight of [`k1093_breaks`]'s breaks, under kde-breeze's `QtFlag`: the
/// paragraph under 12 lines `abc` with 12 more below, in a box 100 high,
/// the selection made before the first frame, then the wheel turned 12
/// lines down, the paragraph wholly above the box; the cursor at p from the
/// paragraph's start, and each of [`short_selections`]. End goes where Qt's
/// does, the editor scrolled to the cursor's line first.
#[test]
fn end_with_a_selection_goes_where_qt_goes_from_a_line_above_the_box() -> TestResult {
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    assert_eq!(breaks.len(), 8);
    let at = |column: usize| Position { line: 12, column };
    for b in &breaks {
        let mut selections = vec![(0, b.column, "p from 0")];
        selections.extend(short_selections(b)?);
        for (anchor, cursor, what) in selections {
            let before = OffBefore::Selection(anchor, cursor);
            let (ended, _, _) = end_off_the_box(&r, b, before, Some(Turn::framed(-3.0)))?;
            assert_eq!(
                ended,
                (at(qt_end_from(b, cursor)?), None),
                "{:?} p {}, {what}",
                b.text,
                b.position
            );
        }
    }
    Ok(())
}

/// End's second step where it finds no place (review 61 M1): the window in
/// the background by the next redraw request, iced reports no caret there,
/// and the collapsed cursor goes where iced's own End takes it from there,
/// never left where the collapse put it. At all eight of
/// [`k1093_breaks`]'s breaks, under kde-breeze's `QtFlag`, the cursor at p
/// selected from the paragraph's start; iced's own End from p moves the
/// cursor at some of them.
#[test]
fn end_with_no_caret_at_the_next_redraw_request_is_iceds_own_from_the_collapsed_cursor()
-> TestResult {
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    assert_eq!(breaks.len(), 8);
    let mut none = kde();
    none.caret.direction_mark = None;
    let room = text_box_room(&r)?;
    let mut moved = 0;
    for b in &breaks {
        let mut content = Content::with_text(&b.text);
        Selected::Set(0, b.column).make(&mut content, 0);
        let sent = Sent::default();
        let size = Size::new(b.width + room, 100.0);
        let mut window = Window::new(logged(&r, &content, &sent)?, size)?;
        window.focus(ID);
        let _ = window.redraw_at(Instant::now());
        let _ = window.event(
            key_event(keyboard::Key::Named(Named::End), None, false),
            mouse::Cursor::Unavailable,
        );
        let tree = std::mem::replace(&mut window.tree, Tree::empty());
        drop(window);
        performed(&mut content, &sent);
        let case = format!("{:?} p {}", b.text, b.position);
        let collapsed = Position {
            line: 0,
            column: b.column,
        };
        assert_eq!(content.cursor().position, collapsed, "{case}");
        let mut window = resumed(&r, &content, &sent, 100.0, size, tree)?;
        let _ = window.event(
            Event::Window(window::Event::Unfocused),
            mouse::Cursor::Unavailable,
        );
        let _ = window.redraw_at(Instant::now());
        drop(window);
        performed(&mut content, &sent);
        let own = end_from(&none, b, b.column)?;
        assert_eq!(content.cursor().position.column, own, "{case}");
        assert_eq!(content.cursor().selection, None, "{case}");
        moved += usize::from(own != b.column);
    }
    assert!(moved > 0, "iced's own End from p moves the cursor nowhere");
    Ok(())
}

/// End's second step only from the cursor End left (review 61 MINOR 1):
/// the cursor moved on before the next redraw request (Left, its line's
/// text unchanged), the press is dropped and the cursor stays where Left
/// put it, not taken to Qt's End place. At all eight of [`k1093_breaks`]'s
/// breaks, under kde-breeze's `QtFlag`, the cursor at p selected from the
/// paragraph's start.
#[test]
fn end_after_the_cursor_moved_on_before_the_next_redraw_request_presses_nothing() -> TestResult {
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    assert_eq!(breaks.len(), 8);
    let room = text_box_room(&r)?;
    for b in &breaks {
        let mut content = Content::with_text(&b.text);
        Selected::Set(0, b.column).make(&mut content, 0);
        let sent = Sent::default();
        let size = Size::new(b.width + room, 100.0);
        let mut window = Window::new(logged(&r, &content, &sent)?, size)?;
        window.focus(ID);
        let _ = window.redraw_at(Instant::now());
        let _ = window.event(
            key_event(keyboard::Key::Named(Named::End), None, false),
            mouse::Cursor::Unavailable,
        );
        let tree = std::mem::replace(&mut window.tree, Tree::empty());
        drop(window);
        performed(&mut content, &sent);
        let case = format!("{:?} p {}", b.text, b.position);
        assert_eq!(content.cursor().position.column, b.column, "{case}");
        content.perform(Action::Move(text_editor::Motion::Left));
        let left = content.cursor().position;
        assert_ne!(left.column, b.column, "{case}: Left moved nothing");
        let mut window = resumed(&r, &content, &sent, 100.0, size, tree)?;
        let _ = window.redraw_at(Instant::now());
        drop(window);
        performed(&mut content, &sent);
        assert_eq!(content.cursor().position, left, "{case}");
        assert_eq!(content.cursor().selection, None, "{case}");
    }
    Ok(())
}

/// kde-more.md K1171, under kde-breeze's `text_area.interaction`
/// `QLineEdit`: in an area holding "alpha beta gamma", "beta" (6..10)
/// selected, the clipboard "CLIP", Ctrl+Insert copies "beta" and sends
/// nothing; Shift+Insert pastes "CLIP"; Shift+Delete cuts "beta". With the
/// caret at 6 and nothing selected Shift+Delete sends nothing. Read-only,
/// Ctrl+Insert copies and the other two send nothing. Under a theme stating
/// no interaction (adwaita) Ctrl+Insert copies nothing.
#[test]
fn ctrl_insert_shift_insert_and_shift_delete_copy_paste_and_cut() -> TestResult {
    use crate::widgets::drop_down::tests::held_key;
    use crate::widgets::text_field::tests::Clip;
    let (ctrl, shift) = (keyboard::Modifiers::CTRL, keyboard::Modifiers::SHIFT);
    // What a press leaves: the actions sent and the clipboard.
    let pressed = |r: &ResolvedTheme,
                   read_only: bool,
                   selected: bool,
                   named: Named,
                   modifiers: keyboard::Modifiers|
     -> Result<(Vec<Action>, Option<String>), String> {
        let mut content = Content::with_text("alpha beta gamma");
        if selected {
            Selected::Set(6, 10).make(&mut content, 0);
        } else {
            content.move_to(text_editor::Cursor {
                position: Position { line: 0, column: 6 },
                selection: None,
            });
        }
        let sent = Sent::default();
        let logged = Rc::clone(&sent);
        let area = TextArea::new(r, &content)
            .map_err(|e| format!("{e:?}"))?
            .on_action(move |action| logged.borrow_mut().push(action))
            .id(ID)
            .size(14.0)
            .height(Length::Fixed(100.0));
        let area = if read_only { area.read_only() } else { area };
        let mut window = Window::new(Element::new(area), SIZE)?;
        window.focus(ID);
        let mut clip = Clip(Some("CLIP".to_owned()));
        let key = held_key(keyboard::Key::Named(named), None, false, modifiers);
        let _ = window.event_with(key, mouse::Cursor::Unavailable, &mut clip);
        drop(window);
        let actions = sent.take();
        Ok((actions, clip.0))
    };
    let r = kde();
    let clip = |text: &str| Some(text.to_owned());
    let edits = |actions: &[Action]| {
        (actions.iter())
            .filter(|action| matches!(action, Action::Edit(_)))
            .count()
    };
    let (sent, copied) = pressed(&r, false, true, Named::Insert, ctrl)?;
    assert_eq!((edits(&sent), copied), (0, clip("beta")), "Ctrl+Insert");
    let (sent, copied) = pressed(&r, false, true, Named::Insert, shift)?;
    assert!(
        matches!(sent.as_slice(), [Action::Edit(text_editor::Edit::Paste(text))] if text.as_str() == "CLIP"),
        "Shift+Insert: {sent:?}"
    );
    assert_eq!(copied, clip("CLIP"), "Shift+Insert");
    let (sent, copied) = pressed(&r, false, true, Named::Delete, shift)?;
    assert!(
        matches!(sent.as_slice(), [Action::Edit(text_editor::Edit::Delete)]),
        "Shift+Delete: {sent:?}"
    );
    assert_eq!(copied, clip("beta"), "Shift+Delete");
    let (sent, copied) = pressed(&r, false, false, Named::Delete, shift)?;
    assert_eq!(
        (edits(&sent), copied),
        (0, clip("CLIP")),
        "Shift+Delete, nothing selected"
    );
    let (sent, copied) = pressed(&r, true, true, Named::Insert, ctrl)?;
    assert_eq!(
        (edits(&sent), copied),
        (0, clip("beta")),
        "read-only Ctrl+Insert"
    );
    for named in [Named::Insert, Named::Delete] {
        let (sent, copied) = pressed(&r, true, true, named, shift)?;
        assert_eq!(
            (edits(&sent), copied),
            (0, clip("CLIP")),
            "read-only {named:?}"
        );
    }
    let adwaita = native_theme::Theme::preset(native_theme::Preset::Adwaita)
        .resolve(&native_theme::ThemeContext::light());
    let (_, copied) = pressed(&adwaita, false, true, Named::Insert, ctrl)?;
    assert_eq!(copied, clip("CLIP"), "adwaita's Ctrl+Insert");
    Ok(())
}

/// Review 62 minor 2: a key that moves nothing between End and the next
/// redraw request (Shift pressed alone) keeps End's second step, which
/// takes the cursor where Qt's End goes (K1158), the selection dropped. At
/// all eight of [`k1093_breaks`]'s breaks, under kde-breeze's `QtFlag`,
/// the cursor at p selected from the paragraph's start.
#[test]
fn end_after_a_key_that_moves_nothing_still_takes_its_second_step() -> TestResult {
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    assert_eq!(breaks.len(), 8);
    let room = text_box_room(&r)?;
    for b in &breaks {
        let mut content = Content::with_text(&b.text);
        Selected::Set(0, b.column).make(&mut content, 0);
        let sent = Sent::default();
        let size = Size::new(b.width + room, 100.0);
        let mut window = Window::new(logged(&r, &content, &sent)?, size)?;
        window.focus(ID);
        let _ = window.redraw_at(Instant::now());
        let _ = window.event(
            key_event(keyboard::Key::Named(Named::End), None, false),
            mouse::Cursor::Unavailable,
        );
        let _ = window.event(
            key_event(keyboard::Key::Named(Named::Shift), None, false),
            mouse::Cursor::Unavailable,
        );
        let mut tree = std::mem::replace(&mut window.tree, Tree::empty());
        drop(window);
        performed(&mut content, &sent);
        let case = format!("{:?} p {}", b.text, b.position);
        assert_eq!(
            (content.cursor().position.column, content.cursor().selection),
            (b.column, None),
            "{case}: collapsed"
        );
        for _ in 1..REDRAW_ROUNDS {
            let mut window = resumed(&r, &content, &sent, 100.0, size, tree)?;
            let _ = window.redraw_at(Instant::now());
            tree = std::mem::replace(&mut window.tree, Tree::empty());
            drop(window);
            performed(&mut content, &sent);
        }
        let want = Position {
            line: 0,
            column: qt_end_from(b, b.column)?,
        };
        assert_eq!(content.cursor().position, want, "{case}");
        assert_eq!(content.cursor().selection, None, "{case}");
    }
    Ok(())
}

/// Review 63 S2: End after Down in the same batch of events, no frame
/// between, the application performing neither before End (iced_winit
/// 0.14.1 `src/lib.rs`, `run_instance`, `AboutToWait`): End goes where Qt's
/// End goes from the line Down took the cursor to (K1147, K1148), not from
/// the caret of the frame before. At all eight of [`k1093_breaks`]'s breaks,
/// under kde-breeze's `QtFlag`, the cursor at the start of a line `abc`
/// above `b`'s paragraph; where Down alone takes it is read first. Review
/// 64 S2: after Shift+Down in the same batch, the selection still standing
/// at the redraw request End waited for, End goes as from a caret at the
/// cursor alone and drops the selection (K1158), to the same place.
#[test]
fn end_after_down_in_the_same_batch_goes_from_the_line_down_took_it_to() -> TestResult {
    use crate::widgets::drop_down::tests::held_key;
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    assert_eq!(breaks.len(), 8);
    let room = text_box_room(&r)?;
    let shift = keyboard::Modifiers::SHIFT;
    let held = |modifiers| Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
    let key = |named: Named| key_event(keyboard::Key::Named(named), None, false);
    let down = key(Named::ArrowDown);
    let end = key(Named::End);
    let shift_down = held_key(keyboard::Key::Named(Named::ArrowDown), None, false, shift);
    let runs = [
        vec![down.clone()],
        vec![down, end.clone()],
        vec![
            held(shift),
            shift_down,
            held(keyboard::Modifiers::empty()),
            end,
        ],
    ];
    for b in &breaks {
        let case = format!("{:?} p {}", b.text, b.position);
        let text = format!("abc\n{}", b.text);
        let size = Size::new(b.width + room, 100.0);
        let mut ended = Vec::with_capacity(runs.len());
        for events in &runs {
            let mut content = Content::with_text(&text);
            content.move_to(text_editor::Cursor {
                position: Position { line: 0, column: 0 },
                selection: None,
            });
            let sent = Sent::default();
            let mut window = Window::new(logged(&r, &content, &sent)?, size)?;
            window.focus(ID);
            let _ = window.redraw_at(Instant::now());
            for event in events {
                let _ = window.event(event.clone(), mouse::Cursor::Unavailable);
            }
            let mut tree = std::mem::replace(&mut window.tree, Tree::empty());
            drop(window);
            performed(&mut content, &sent);
            for _ in 0..REDRAW_ROUNDS {
                let mut window = resumed(&r, &content, &sent, 100.0, size, tree)?;
                let _ = window.redraw_at(Instant::now());
                tree = std::mem::replace(&mut window.tree, Tree::empty());
                drop(window);
                performed(&mut content, &sent);
            }
            ended.push(content.cursor());
        }
        let [down, end, shift_end] = ended[..] else {
            return Err(format!("{case}: three runs").into());
        };
        assert_eq!(down.position.line, 1, "{case}: Down");
        let want = Position {
            line: 1,
            column: qt_end_from(b, down.position.column)?,
        };
        assert_eq!((end.position, end.selection), (want, None), "{case}");
        assert_eq!(
            (shift_end.position, shift_end.selection),
            (want, None),
            "{case}: Shift+Down"
        );
    }
    Ok(())
}

/// K1093: End on a visual line that wraps at one space stops before the
/// space, at all eight of [`k1093_breaks`]'s breaks, under kde-breeze's
/// `caret.direction_mark` `QtFlag`, which states the rule; iced's own End,
/// under a theme that states no mark, goes elsewhere at some of them
/// (cosmic-text's End goes to the visual line's last glyph).
#[test]
fn end_on_a_wrapped_line_stops_before_its_space_as_k1093_reads() -> TestResult {
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    assert_eq!(breaks.len(), 8);
    let spaces: Vec<usize> = breaks.iter().map(|b| b.space).collect();
    assert_eq!(ends_at(&r, &breaks)?, spaces);
    let mut none = kde();
    none.caret.direction_mark = None;
    let own = ends_at(&none, &breaks)?;
    assert!(
        own.iter().zip(&spaces).any(|(own, space)| own != space),
        "iced's own End: {own:?}"
    );
    Ok(())
}

/// Where End from p, the caret K1093 shows on the line after the break,
/// leaves the caret at each of `breaks`, the area built again between its
/// last redraw and the key where `rebuilt`: the byte, for each break.
fn ends_from_the_break(
    r: &ResolvedTheme,
    breaks: &[LaidBreak],
    rebuilt: bool,
) -> Result<Vec<usize>, String> {
    let room = text_box_room(r)?;
    let mut ends = Vec::new();
    for b in breaks {
        let mut content = Content::with_text(&b.text);
        content.move_to(text_editor::Cursor {
            position: Position {
                line: 0,
                column: b.column,
            },
            selection: None,
        });
        let sent = Sent::default();
        let mut window = Window::new(
            logged(r, &content, &sent)?,
            Size::new(b.width + room, SIZE.height),
        )?;
        window.focus(ID);
        let _ = window.redraw_at(Instant::now());
        if rebuilt {
            window.rebuild(logged(r, &content, &sent)?);
        }
        let _ = window.event(
            key_event(keyboard::Key::Named(Named::End), None, false),
            mouse::Cursor::Unavailable,
        );
        drop(window);
        performed(&mut content, &sent);
        ends.push(content.cursor().position.column);
    }
    Ok(ends)
}

/// End from the caret after a wrapped space, which K1093 shows on the next
/// line, goes to the same place whether or not the area was built again
/// since its last redraw (review 56's MINOR 4: a rebuild clears the flag
/// the last redraw laid, and End reads the line the caret is shown on).
#[test]
fn end_after_a_wrapped_space_goes_alike_after_a_rebuild() -> TestResult {
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    let still = ends_from_the_break(&r, &breaks, false)?;
    let rebuilt = ends_from_the_break(&r, &breaks, true)?;
    assert_eq!(rebuilt, still, "built again before End");
    Ok(())
}

/// Where a press past the trailing end of the line before each of
/// [`k1093_breaks`]'s breaks leaves the caret in an area of `r`, the
/// application performing iced's press before the area is built again and
/// its next frame: the byte, for each break.
fn presses_at(r: &ResolvedTheme, breaks: &[LaidBreak]) -> Result<Vec<usize>, String> {
    let mut places = Vec::new();
    for b in breaks {
        let (line, column) = pressed_in(r, b, PressFrom::Unfocused)?;
        if line != 0 {
            return Err(format!("{:?}: the press went to line {line}", b.text));
        }
        places.push(column);
    }
    Ok(places)
}

/// Where the caret stands before a press in [`pressed_in`].
#[derive(Clone, Copy, Debug)]
enum PressFrom {
    /// The area without the focus, its one line the break's paragraph.
    Unfocused,
    /// The area focused, a line `abc` above the paragraph, the caret in it.
    Above,
    /// As `Above`, the line's `ab` selected.
    Selected,
    /// The area focused, a line `abc` below the paragraph, the caret in it.
    Below,
}

/// The line and byte where a single press past the trailing end of the
/// line before `b`'s break leaves the caret in an area of `r` from `from`,
/// the application performing the actions the press sent and no more: what
/// the first frame after the press shows.
fn pressed_in(r: &ResolvedTheme, b: &LaidBreak, from: PressFrom) -> Result<(usize, usize), String> {
    let room = text_box_room(r)?;
    let at = |line, column| Position { line, column };
    let (text, line, cursor) = match from {
        PressFrom::Unfocused => (b.text.clone(), 0, None),
        PressFrom::Above => (format!("abc\n{}", b.text), 1, Some((at(0, 1), None))),
        PressFrom::Selected => (
            format!("abc\n{}", b.text),
            1,
            Some((at(0, 2), Some(at(0, 0)))),
        ),
        PressFrom::Below => (format!("{}\nabc", b.text), 0, Some((at(1, 1), None))),
    };
    let mut content = Content::with_text(&text);
    if let Some((position, selection)) = cursor {
        content.move_to(text_editor::Cursor {
            position,
            selection,
        });
    }
    let sent = Sent::default();
    // Two lines higher under the paragraph, where the editor would scroll
    // to show the caret on its last line, so the press lands where laid.
    let more = match from {
        PressFrom::Below => 2.0 * b.line_height,
        PressFrom::Unfocused | PressFrom::Above | PressFrom::Selected => 0.0,
    };
    let size = Size::new(b.width + room, SIZE.height + more);
    let mut window = Window::new(logged_high(r, &content, &sent, 100.0 + more)?, size)?;
    if cursor.is_some() {
        window.focus(ID);
    }
    let text_box = (window.node.bounds()).shrink(Padding::new(ICED_EDITOR_PADDING));
    // Halfway between the line's trailing text end and the area's edge.
    let x = if b.rtl {
        (b.above.0 - ICED_EDITOR_PADDING) / 2.0
    } else {
        (b.above.1 + b.width + ICED_EDITOR_PADDING) / 2.0
    };
    let lines_above = line as f32 * b.line_height;
    let point = mouse::Cursor::Available(Point::new(
        text_box.x + x,
        text_box.y + lines_above + b.above_top + b.line_height / 2.0,
    ));
    let _ = window.redraw_at(Instant::now());
    for event in [
        mouse::Event::ButtonPressed(mouse::Button::Left),
        mouse::Event::ButtonReleased(mouse::Button::Left),
    ] {
        let _ = window.event(Event::Mouse(event), point);
    }
    drop(window);
    performed(&mut content, &sent);
    let position = content.cursor().position;
    Ok((position.line, position.column))
}

/// K1095: a press past the trailing end of a visual line that wraps at
/// one space puts the caret before the space in a left-to-right
/// paragraph, after it (the next line's start) in a right-to-left one, at
/// all eight of [`k1093_breaks`]'s breaks, under kde-breeze's `QtFlag`; the
/// press's own action puts it there, before the application performs it,
/// so the first frame after the press shows Qt's place, from an area
/// without the focus and from one focused with the caret, or a selection,
/// on a line above the paragraph, or the caret on a line below it; under a
/// theme that states no mark, iced's own press goes elsewhere at some of
/// them. Where the face is not static Noto Sans Regular, only the breaks
/// of a paragraph the box shows whole ([`paragraph_shown`]).
#[test]
fn a_press_past_a_wrapped_lines_end_goes_where_k1095_reads() -> TestResult {
    let face = not_static_noto_sans()?;
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    let breaks: Vec<LaidBreak> = match &face {
        Some(reason) => {
            let mut shown = Vec::new();
            for b in breaks {
                if paragraph_shown(&b)? {
                    shown.push(b);
                } else {
                    println!(
                        "skipped: {:?} at {}, past the box: {reason}",
                        b.text, b.width
                    );
                }
            }
            shown
        }
        None => breaks,
    };
    let want: Vec<usize> = (breaks.iter())
        .map(|b| if b.rtl { b.column } else { b.space })
        .collect();
    assert_eq!(presses_at(&r, &breaks)?, want);
    for from in [PressFrom::Above, PressFrom::Selected, PressFrom::Below] {
        let line = match from {
            PressFrom::Above | PressFrom::Selected => 1,
            PressFrom::Unfocused | PressFrom::Below => 0,
        };
        for (b, &want) in breaks.iter().zip(&want) {
            assert_eq!(
                pressed_in(&r, b, from)?,
                (line, want),
                "{from:?}: {:?} p {}",
                b.text,
                b.position
            );
        }
    }
    let mut none = kde();
    none.caret.direction_mark = None;
    let own = presses_at(&none, &breaks)?;
    assert!(
        own.iter().zip(&want).any(|(own, want)| own != want),
        "iced's own press: {own:?}"
    );
    Ok(())
}

/// Review 57's S2: the press is found from the caret by laying no more
/// lines than the text box shows, and one more. A break's paragraph and
/// 200 lines `abc` under it, in a box 100 high, the press past the
/// paragraph's line before the break: from a caret on the line after the
/// paragraph, and on the line as many lines down as the box shows (the
/// walk up to the paragraph and its own line, one more), it goes where
/// K1095 reads; from one a line further down (review 58 MINOR 2), and
/// from one on the last line, 200 lines down, it is iced's own (`None`).
#[test]
fn a_press_found_past_more_lines_than_the_box_shows_is_iceds_own() -> TestResult {
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    let b = breaks.iter().find(|b| !b.rtl).ok_or("no break")?;
    let renderer = crate::widgets::text_field::tests::renderer()?;
    let mut content = Content::with_text(&format!("{}{}", b.text, "\nabc".repeat(200)));
    let text_box = Rectangle::new(
        Point::new(ICED_EDITOR_PADDING, ICED_EDITOR_PADDING),
        Size::new(b.width, 100.0 - 2.0 * ICED_EDITOR_PADDING),
    );
    let at = Point::new(
        text_box.x + (b.above.1 + b.width + ICED_EDITOR_PADDING) / 2.0,
        text_box.y + b.above_top + b.line_height / 2.0,
    );
    let paragraph_lines = {
        let area = TextArea::new(&r, &content)?.on_action(|_| ()).size(14.0);
        let (_, paragraph) = area.laid_line(&renderer, 0, b.width).ok_or("not laid")?;
        visual_lines(&paragraph).ok_or("no runs")?.len()
    };
    let shown = (text_box.height / b.line_height).ceil() as usize;
    assert!(shown + 1 < 200, "the box shows {shown} lines");
    for (line, found) in [(1, true), (shown, true), (shown + 1, false), (200, false)] {
        content.move_to(text_editor::Cursor {
            position: Position { line, column: 1 },
            selection: None,
        });
        let area = TextArea::new(&r, &content)?.on_action(|_| ()).size(14.0);
        let above = (paragraph_lines + line - 1) as f32 * b.line_height;
        let caret = Rectangle::new(
            Point::new(text_box.x, text_box.y + above),
            Size::new(1.0, b.line_height),
        );
        assert_eq!(
            area.press_target(&renderer, text_box, caret, at).is_some(),
            found,
            "the caret on line {line}"
        );
    }
    Ok(())
}

/// Review 57's M1: a line a triple click chose, moved on by Shift+Down,
/// holds more than from the selection's start, so no press is found from
/// it, whatever caret iced reports: here one on the visual line after the
/// break, at its left end, at K1093's place and at its right end.
#[test]
fn a_line_selection_moved_on_finds_no_press_target() -> TestResult {
    let r = kde();
    let (breaks, _) = k1093_breaks(&r)?;
    let renderer = crate::widgets::text_field::tests::renderer()?;
    for b in &breaks {
        let mut content = Content::with_text(&format!("{}\nabc", b.text));
        content.move_to(text_editor::Cursor {
            position: Position {
                line: 0,
                column: b.next,
            },
            selection: None,
        });
        content.perform(text_editor::Action::SelectLine);
        content.perform(text_editor::Action::Select(Motion::Down));
        let text_box = Rectangle::new(
            Point::new(ICED_EDITOR_PADDING, ICED_EDITOR_PADDING),
            Size::new(b.width, 100.0 - 2.0 * ICED_EDITOR_PADDING),
        );
        let at = Point::new(
            text_box.x + (b.above.1 + b.width + ICED_EDITOR_PADDING) / 2.0,
            text_box.y + b.above_top + b.line_height / 2.0,
        );
        let area = TextArea::new(&r, &content)?.on_action(|_| ()).size(14.0);
        for x in [0.0, b.x, b.width - 1.0] {
            let caret = Rectangle::new(
                Point::new(text_box.x + x, text_box.y + b.above_top + b.line_height),
                Size::new(1.0, b.line_height),
            );
            assert_eq!(
                area.press_target(&renderer, text_box, caret, at),
                None,
                "{:?} p {}, the caret at {x}",
                b.text,
                b.position
            );
        }
    }
    Ok(())
}

/// `abcd אבגד␣␣הוזח qrst` at the narrowest width from 40 to 400 at which
/// cosmic-text lays the first of the two spaces at the first line's end and
/// starts the next line at הוזח (position 11), every line inside the width.
fn two_space_break(r: &ResolvedTheme) -> Result<LaidBreak, String> {
    use iced_core::text::{Paragraph as _, Renderer as _};
    use iced_widget::graphics::text::Paragraph as Laid;
    let text = "abcd אבגד  הוזח qrst".to_owned();
    let position = 11;
    let byte = |position: usize| text.char_indices().nth(position).map(|(at, _)| at);
    let (Some(column), Some(next), Some(space), Some(first_space)) = (
        byte(position),
        byte(position + 1),
        byte(position - 1),
        byte(position - 2),
    ) else {
        return Err("no break".into());
    };
    let probe = Content::with_text("");
    let window = Window::new(area(r, &probe).map_err(|e| format!("{e:?}"))?, SIZE)?;
    let font = window.renderer.default_font();
    let lay = |width: f32| {
        Laid::with_text(text::Text {
            content: text.as_str(),
            bounds: Size::new(width, f32::INFINITY),
            size: Pixels(14.0),
            line_height: text::LineHeight::default(),
            font,
            align_x: text::Alignment::Default,
            align_y: alignment::Vertical::Top,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::default(),
        })
    };
    let starts_at = |run: &iced_widget::graphics::text::cosmic_text::LayoutRun<'_>| {
        run.glyphs.iter().map(|glyph| glyph.start).min()
    };
    let fits = |width: f32| {
        let laid = lay(width);
        let runs: Vec<_> = laid.buffer().layout_runs().collect();
        let index = runs.iter().position(|run| starts_at(run) == Some(column));
        index
            .and_then(|index| index.checked_sub(1))
            .is_some_and(|above| {
                runs.get(above).is_some_and(|above| {
                    above.glyphs.iter().any(|glyph| glyph.start == first_space)
                })
            })
            && runs.iter().all(|run| run.line_w <= width)
    };
    let width = (40..400)
        .map(|width| width as f32)
        .find(|&width| fits(width))
        .ok_or("no width lays the first space at the line's end")?;
    let laid = lay(width);
    let runs: Vec<_> = laid.buffer().layout_runs().collect();
    let index = (runs.iter())
        .position(|run| starts_at(run) == Some(column))
        .ok_or("no line")?;
    let above = (index.checked_sub(1))
        .and_then(|before| runs.get(before))
        .ok_or("no line above")?;
    let ends = (above.glyphs.iter()).fold((f32::INFINITY, 0.0_f32), |(l, r), glyph| {
        (l.min(glyph.x), r.max(glyph.x + glyph.w))
    });
    Ok(LaidBreak {
        text: text.clone(),
        position,
        width,
        column,
        next,
        space,
        at: AtBreak::RunStart,
        x: 0.0,
        flag_left: false,
        rtl: false,
        above: ends,
        above_top: above.line_top,
        line_height: above.line_height,
    })
}

/// A pixel's column and row.
type Pixel = (i32, i32);

/// The stem's column and row of the caret at byte `column` of `text`, in
/// an area of `r` whose text box is `width` wide, and the column and row
/// of the caret iced reports, floored as the area floors a caret it
/// places itself (K808).
fn stem_at(
    r: &ResolvedTheme,
    text: &str,
    column: usize,
    width: f32,
) -> Result<(Pixel, Pixel), String> {
    let mut content = Content::with_text(text);
    content.move_to(text_editor::Cursor {
        position: Position { line: 0, column },
        selection: None,
    });
    let room = text_box_room(r)?;
    let mut window = Window::new(
        area(r, &content).map_err(|e| format!("{e:?}"))?,
        Size::new(width + room, SIZE.height),
    )?;
    window.focus(ID);
    let changed = state_of::<State>(&window.tree).ok_or("no state")?.changed;
    let (stem, _) = caret_shown_at(&mut window, changed + Duration::from_millis(1250))?;
    let iced = (state_of::<State>(&window.tree).and_then(|state| state.caret_at))
        .ok_or("iced reports no caret")?;
    Ok((stem, (iced.x.floor() as i32, iced.y.floor() as i32)))
}

/// Two spaces at a break, which K1093 and K1095 did not read, the first
/// laid at the line's end (review 56's M1): under kde-breeze's `QtFlag` the
/// caret after them stands where iced stands it, on iced's line, its column
/// floored as the area floors the caret it places (K808), and End on the
/// line before and a press past its end leave the caret where iced's own
/// do (as under no `direction_mark`).
#[test]
fn at_two_spaces_the_caret_end_and_press_are_iceds() -> TestResult {
    let r = kde();
    let mut none = kde();
    none.caret.direction_mark = None;
    let b = two_space_break(&r)?;
    let (stem, iced) = stem_at(&r, &b.text, b.column, b.width)?;
    assert_eq!(
        stem, iced,
        "the caret after the two spaces, {} wide",
        b.width
    );
    let breaks = [b];
    assert_eq!(ends_at(&r, &breaks)?, ends_at(&none, &breaks)?, "End");
    assert_eq!(
        presses_at(&r, &breaks)?,
        presses_at(&none, &breaks)?,
        "a press"
    );
    Ok(())
}

/// A theme switched under a still cursor lays the caret's flag again: from
/// kde-breeze's `QtFlag` (K808) to a theme that states no
/// `direction_mark`, the caret at the end of `abc אבג` loses its flag and
/// stands where iced stands it, as in an area built under that theme.
#[test]
fn a_theme_switched_under_a_still_cursor_lays_the_flag_again() -> TestResult {
    let r = kde();
    let mut none = kde();
    none.caret.direction_mark = None;
    let mut content = Content::with_text("abc אבג");
    content.perform(Action::Move(Motion::DocumentEnd));
    let built = |r: &ResolvedTheme| area(r, &content).map_err(|e| format!("{e:?}"));
    let mut window = Window::new(built(&r)?, SIZE)?;
    window.focus(ID);
    let changed = state_of::<State>(&window.tree).ok_or("no state")?.changed;
    let (_, flagged) = caret_shown_at(&mut window, changed + Duration::from_millis(1250))?;
    assert!(!flagged.is_empty(), "kde-breeze flags the caret");
    window.rebuild(built(&none)?);
    let switched = caret_shown_at(&mut window, changed + Duration::from_millis(2250))?;
    let mut own = Window::new(built(&none)?, SIZE)?;
    own.focus(ID);
    let own_changed = state_of::<State>(&own.tree).ok_or("no state")?.changed;
    let unflagged = caret_shown_at(&mut own, own_changed + Duration::from_millis(1250))?;
    assert_eq!(switched, unflagged, "the switched theme's caret");
    Ok(())
}

/// A caret flagged under K808 on a line scrolled partly out at the area's
/// top keeps its flag where it is at the caret's own top, cut to the text
/// box as the caret is: the rows left are K808's, as many higher as the
/// line's top is cut.
#[test]
fn a_flag_on_a_line_cut_at_the_top_stands_at_the_carets_own_top() -> TestResult {
    let r = kde();
    let text = ["abc אבג"; 12].join("\n");
    // A page down puts the caret at the start of a line whose bottom the
    // area's height cuts, scrolling the text by less than a line; four
    // lines more and the caret's line is at the top, cut by as much.
    let steps = [Action::Move(Motion::PageDown), Action::Scroll { lines: 4 }];
    let (_, _, rest) = area_caret_laid(&r, &text, &[], &steps)?;
    let right = [(1, 1), (2, 2), (1, 3)];
    let higher = |cut: i32| -> Vec<(i32, i32)> {
        (right.iter())
            .map(|&(x, y)| (x, y - cut))
            .filter(|&(_, y)| y >= 0)
            .collect()
    };
    assert!(
        (1..=3).any(|cut| rest == higher(cut)),
        "the flag's rows: {rest:?}"
    );
    Ok(())
}
