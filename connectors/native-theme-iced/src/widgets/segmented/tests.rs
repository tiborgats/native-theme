use std::cell::RefCell;
use std::rc::Rc;

use iced_core::keyboard::key;
use iced_core::text::LineHeight;
use iced_core::widget::operation::focusable;
use iced_core::{Pixels, Point};
use native_theme::{Preset, Stroke, ThemeContext};

use super::*;
use crate::widgets::drop_down::tests::{framed, key_event, near, send, send_told};
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};

mod gtk;
mod margin;
mod winui;

const SIZE: Size = Size::new(400.0, 120.0);
const ID: &str = "segments";
const LABELS: [&str; 3] = ["Day", "Week", "Month"];

type Chosen = Rc<RefCell<Vec<usize>>>;

/// A label of 14 px on a line of 18, as a 10 pt Noto Sans line is (K28).
fn label(text: &str) -> El<'_> {
    iced_widget::text(text)
        .size(Pixels(14.0))
        .line_height(LineHeight::Absolute(Pixels(18.0)))
        .into()
}

/// [`label`] in a box 40 wide, so that the segments' edges fall on whole
/// pixels and their lines are read whole.
fn whole(text: &str) -> El<'_> {
    iced_widget::container(label(text))
        .width(Length::Fixed(40.0))
        .into()
}

/// The control of `r` of [`LABELS`] ([`whole`]), the one at `selected`
/// chosen, 20 in from the window's corner, each choice pushed to the list
/// returned.
fn window_of(
    r: &ResolvedTheme,
    selected: usize,
    enabled: bool,
) -> Result<(Window<'static>, Chosen), Box<dyn std::error::Error>> {
    let chosen: Chosen = Rc::default();
    let push = Rc::clone(&chosen);
    let control = Segmented::new(
        r,
        LABELS.iter().map(|t| whole(t)).collect(),
        selected,
        move |i| {
            push.borrow_mut().push(i);
        },
    )?
    .enabled(enabled)
    .id(widget::Id::new(ID));
    Ok((Window::new(framed(control, None), SIZE)?, chosen))
}

/// The segments' boxes.
fn segments(window: &Window<'_>) -> Vec<Rectangle> {
    Layout::new(&window.node)
        .children()
        .next()
        .map(|control| control.children().map(|s| s.bounds()).collect())
        .unwrap_or_default()
}

/// A part's uniform line colour.
fn line_color(part: &native_theme::PartStyle) -> Option<Color> {
    match &part.stroke {
        Stroke::Uniform { color, .. } => Some(crate::to_color(*color)),
        _ => None,
    }
}

fn segment_part(
    r: &ResolvedTheme,
    flags: WidgetState,
    at: GroupPosition,
) -> native_theme::PartStyle {
    r.segmented_control
        .segment(StyleQuery::new(flags).position(at))
}

/// The pixel at logical `(x, y)` of a scale 1 shot.
fn px(window: &Window<'_>, shot: &[u8], x: f32, y: f32) -> Option<[u8; 3]> {
    window.pixel(shot, 1.0, x as u32, y as u32)
}

/// kde-breeze's gap of -1: each segment starts on its neighbour's last
/// column, which holds one line, the resting segments' (K19, K25).
#[test]
fn neighbours_share_one_line() -> TestResult {
    let r = kde();
    assert_eq!(r.segmented_control.segment_gap, Some(-1.0));
    let (mut window, _) = window_of(&r, 3, true)?;
    let s = segments(&window);
    let (Some(a), Some(b)) = (s.first(), s.get(1)) else {
        return Err("no segments".into());
    };
    assert_eq!(b.x, a.x + a.width - 1.0, "{a:?} {b:?}");
    let shot = window.shot(1.0);
    let line =
        line_color(&segment_part(&r, WidgetState::NONE, GroupPosition::Middle)).ok_or("no line")?;
    let y = a.y + a.height / 2.0;
    assert!(
        near(px(&window, &shot, b.x, y), line, 2.0),
        "the shared column"
    );
    assert!(
        !near(px(&window, &shot, b.x + 1.0, y), line, 2.0),
        "one line, not two"
    );
    Ok(())
}

/// A selected middle segment's highlighted line lies on all four of its
/// sides, the columns it shares with both neighbours included (K24, K25).
#[test]
fn the_blue_line_on_all_four_sides_of_a_middle_segment() -> TestResult {
    let r = kde();
    let (mut window, _) = window_of(&r, 1, true)?;
    let middle = *segments(&window).get(1).ok_or("no segment")?;
    let shot = window.shot(1.0);
    let blue = line_color(&segment_part(
        &r,
        WidgetState::SELECTED,
        GroupPosition::Middle,
    ))
    .ok_or("no line")?;
    let rest =
        line_color(&segment_part(&r, WidgetState::NONE, GroupPosition::Middle)).ok_or("no line")?;
    assert_ne!(blue, rest, "the selected line is the highlight's");
    let (left, right) = (middle.x, middle.x + middle.width - 1.0);
    let (top, bottom) = (middle.y, middle.y + middle.height - 1.0);
    let (cx, cy) = (middle.center_x(), middle.center_y());
    for (side, x, y) in [
        ("left", left, cy),
        ("right", right, cy),
        ("top", cx, top),
        ("bottom", cx, bottom),
    ] {
        assert!(
            near(px(&window, &shot, x, y), blue, 2.0),
            "{side}: {:?}",
            px(&window, &shot, x, y)
        );
    }
    Ok(())
}

/// The first segment selected: drawn after its later neighbour, so the
/// column they share holds its highlighted line (K25).
#[test]
fn highlighted_segments_are_drawn_last() -> TestResult {
    let r = kde();
    let (mut window, _) = window_of(&r, 0, true)?;
    let second = *segments(&window).get(1).ok_or("no segment")?;
    let shot = window.shot(1.0);
    let blue = line_color(&segment_part(
        &r,
        WidgetState::SELECTED,
        GroupPosition::First,
    ))
    .ok_or("no line")?;
    assert!(near(
        px(&window, &shot, second.x, second.center_y()),
        blue,
        2.0
    ));
    Ok(())
}

/// K28: a label on a line of 18 in a segment 30 high, its padding 5 inside
/// a 1 px line; each segment at least as wide as high; the control the
/// segments' widths less one shared column per neighbour.
#[test]
fn width_and_height_of_k28() -> TestResult {
    let r = kde();
    assert_eq!(r.segmented_control.segment_at_least_square, Some(true));
    let (window, _) = window_of(&r, 0, true)?;
    let s = segments(&window);
    let control = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no control")?;
    let labels: Vec<Rectangle> = control
        .children()
        .filter_map(|s| s.children().next().map(|l| l.bounds()))
        .collect();
    for (segment, label) in s.iter().zip(&labels) {
        assert_eq!(segment.height, 30.0, "{segment:?}");
        assert_eq!(segment.width, (label.width + 12.0).max(30.0), "{segment:?}");
        assert_eq!(label.center_x(), segment.center_x());
    }
    let sum: f32 = s.iter().map(|s| s.width).sum();
    assert_eq!(control.bounds().width, sum - 2.0);
    Ok(())
}

/// Plain text labels, whose advances are fractional: under kde-breeze's
/// `font_whole_pixels` each label is its advance rounded up, as Qt's font
/// metrics give it (K180), so every segment's left and right edges lie on
/// whole pixels from the control's.
#[test]
fn segment_edges_lie_on_whole_pixels() -> TestResult {
    let r = kde();
    assert_eq!(r.typography.font_whole_pixels, Some(true));
    let labels = ["Day", "Week", "Month", "Fortnight"]
        .iter()
        .map(|t| label(t))
        .collect();
    let control = Segmented::new(&r, labels, 0, |_| ())?;
    let window = Window::new(framed(control, None), SIZE)?;
    let origin = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no control")?
        .bounds();
    let s = segments(&window);
    assert_eq!(s.len(), 4);
    for segment in s {
        for edge in [segment.x - origin.x, segment.x + segment.width - origin.x] {
            assert_eq!(edge.fract(), 0.0, "{segment:?} in {origin:?}");
        }
    }
    Ok(())
}

/// `index_of` finds each state of the table at its place, and no other
/// flags.
#[test]
fn index_of_agrees_with_the_table() {
    for (i, (flags, name)) in table_states().into_iter().enumerate() {
        assert_eq!(index_of(flags), Some(i), "{name}");
    }
    assert_eq!(index_of(WidgetState::CHECKED), None);
    assert_eq!(index_of(WidgetState::DISABLED | WidgetState::FOCUSED), None);
}

/// A disabled segment under the pointer is outlined in the line
/// kde-breeze states for it, the Disabled group's highlight (kde-more.md
/// K223), and the others stay as they are. Without the code it does not
/// answer the pointer.
#[test]
fn a_disabled_segment_under_the_pointer_has_its_stated_line() -> TestResult {
    let r = kde();
    let (mut window, _) = window_of(&r, 0, false)?;
    let s = segments(&window);
    let (Some(middle), Some(last)) = (s.get(1), s.get(2)) else {
        return Err("no segments".into());
    };
    let line = |flags: WidgetState| {
        line_color(&segment_part(
            &r,
            WidgetState::DISABLED | flags,
            GroupPosition::Last,
        ))
    };
    let rest = line(WidgetState::NONE).ok_or("no line")?;
    let hovered = line(WidgetState::HOVER).ok_or("no hovered line")?;
    assert_ne!(rest, hovered);
    let away = window.shot(1.0);
    let over = window.shot_under(1.0, mouse::Cursor::Available(last.center()));
    for (shot, want) in [(&away, rest), (&over, hovered)] {
        let drawn = px(&window, shot, last.center_x(), last.y);
        assert!(near(drawn, want, 2.0), "{drawn:?}, not {want:?}");
        let other = px(&window, shot, middle.center_x(), middle.y);
        assert!(near(other, rest, 2.0), "{other:?}, not {rest:?}");
    }
    Ok(())
}

/// A disabled segment the theme draws under the pointer as at rest is faded
/// as there, and the separators beside it stay. Compared with the enabled
/// hovered one alone it was drawn unfaded.
#[test]
fn a_disabled_segment_a_theme_keeps_is_faded_under_the_pointer() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let sc = &r.segmented_control;
    assert!(sc.disabled_opacity.is_some_and(|opacity| opacity < 1.0));
    let (mut window, _) = window_of(&r, 0, false)?;
    let last = *segments(&window).get(2).ok_or("no segment")?;
    let away = window.shot(1.0);
    let over = window.shot_under(1.0, mouse::Cursor::Available(last.center()));
    assert!(over == away, "it answers the pointer");
    Ok(())
}

/// A segment narrower than high is square, where the theme says so.
#[test]
fn a_one_letter_segment_is_square() -> TestResult {
    let r = kde();
    let control = Segmented::new(&r, vec![label("A"), label("B")], 0, |_| ())?;
    let window = Window::new(framed(control, None), SIZE)?;
    for segment in segments(&window) {
        assert_eq!(segment.width, segment.height, "{segment:?}");
    }
    Ok(())
}

/// The first segment's outer corners rounded, a middle one's square; from
/// right to left the first segment stands right-most, its right corners
/// rounded (K26).
#[test]
fn outer_corners_by_position() -> TestResult {
    let white = Color::WHITE;
    let r = kde();
    let (mut window, _) = window_of(&r, 3, true)?;
    let s = segments(&window);
    let (Some(first), Some(middle)) = (s.first(), s.get(1)) else {
        return Err("no segments".into());
    };
    let shot = window.shot(1.0);
    assert!(near(px(&window, &shot, first.x, first.y), white, 2.0));
    assert!(!near(
        px(&window, &shot, middle.x + 1.0, middle.y),
        white,
        2.0
    ));
    let rtl = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let (mut window, _) = window_of(&rtl, 3, true)?;
    let s = segments(&window);
    let (Some(first), Some(last)) = (s.first(), s.last()) else {
        return Err("no segments".into());
    };
    assert!(first.x > last.x, "the first stands right-most: {s:?}");
    let shot = window.shot(1.0);
    let right = first.x + first.width - 1.0;
    assert!(near(px(&window, &shot, right, first.y), white, 2.0));
    assert!(!near(px(&window, &shot, first.x, first.y), white, 2.0));
    Ok(())
}

/// kde-breeze states no ring (K33): a segment focused by key draws nothing
/// round the control; its highlighted line shows the focus (K24).
#[test]
fn kde_draws_no_track_and_no_ring() -> TestResult {
    let r = kde();
    let (mut window, _) = window_of(&r, 3, true)?;
    let _ = send(
        &mut window,
        key_event(keyboard::Key::Named(key::Named::Tab), None, false),
        mouse::Cursor::Unavailable,
    );
    window.focus(ID);
    let s = segments(&window);
    let first = *s.first().ok_or("no segment")?;
    let shot = window.shot(1.0);
    let blue = line_color(&segment_part(
        &r,
        WidgetState::FOCUS_VISIBLE,
        GroupPosition::First,
    ))
    .ok_or("no line")?;
    assert!(near(
        px(&window, &shot, first.x, first.center_y()),
        blue,
        2.0
    ));
    let control = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no control")?
        .bounds();
    for (x, y) in [
        (control.x - 1.0, control.center_y()),
        (control.x - 2.0, control.center_y()),
        (control.center_x(), control.y - 1.0),
        (control.x + control.width, control.center_y()),
    ] {
        assert!(
            near(px(&window, &shot, x, y), Color::WHITE, 2.0),
            "({x}, {y})"
        );
    }
    Ok(())
}

/// Every enabled segment is a Tab stop in index order; Space and Select
/// choose the focused one at the key's release; Enter, Return and the
/// arrows are not taken; a disabled control takes no focus.
#[test]
fn every_segment_a_tab_stop_space_chooses() -> TestResult {
    let r = kde();
    let (mut window, chosen) = window_of(&r, 0, true)?;
    let tab = |window: &mut Window<'_>| {
        let _ = send(
            window,
            key_event(keyboard::Key::Named(key::Named::Tab), None, false),
            mouse::Cursor::Unavailable,
        );
        window.operate_chained(focusable::focus_next::<()>());
    };
    tab(&mut window);
    assert_eq!(window.focused(), Some(widget::Id::new(ID)), "the first");
    tab(&mut window);
    let space = key_event(keyboard::Key::Named(key::Named::Space), Some(" "), false);
    let (captured, told) = send_told(&mut window, space, mouse::Cursor::Unavailable);
    assert!(captured && told == 0, "Space acts at its release");
    let release = Event::Keyboard(keyboard::Event::KeyReleased {
        key: keyboard::Key::Named(key::Named::Space),
        modified_key: keyboard::Key::Named(key::Named::Space),
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::default(),
    });
    let _ = send(&mut window, release, mouse::Cursor::Unavailable);
    assert_eq!(
        *chosen.borrow(),
        vec![1],
        "the second segment, focused second"
    );
    for named in [
        key::Named::Enter,
        key::Named::ArrowRight,
        key::Named::ArrowLeft,
    ] {
        let (captured, told) = send_told(
            &mut window,
            key_event(keyboard::Key::Named(named), None, false),
            mouse::Cursor::Unavailable,
        );
        assert!(!captured && told == 0, "{named:?}");
    }
    assert_eq!(chosen.borrow().len(), 1);
    let (mut window, _) = window_of(&r, 0, false)?;
    tab(&mut window);
    assert_eq!(window.focused(), None, "disabled: no Tab stop");
    Ok(())
}

/// Where the theme states no `button.interaction`, the control,
/// which iced lacks, keeps a press choosing a segment and binds no key
/// (`native_theme`'s `ButtonWidget::interaction`): a left press chooses at
/// the press and gives no focus, its release does nothing, its segments
/// are no Tab stops and take no focus, as iced's buttons, and none takes
/// Space, Select or Enter.
#[test]
fn without_an_interaction_a_press_chooses_and_no_key_does() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.button.interaction = None;
    let (mut window, chosen) = window_of(&r, 0, true)?;
    let second = *segments(&window).get(1).ok_or("no second segment")?;
    let at = mouse::Cursor::Available(second.center());
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    let (captured, told) = send_told(&mut window, press, at);
    assert!(captured && told == 1, "the press chooses");
    assert_ne!(window.focused(), Some(widget::Id::new(ID)), "no focus");
    let release = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
    assert_eq!(send_told(&mut window, release, at).1, 0, "the release");
    window.operate_chained(focusable::focus_next::<()>());
    assert_eq!(window.focused(), None, "no Tab stop");
    window.focus(ID);
    assert_eq!(window.focused(), None, "no focus");
    for named in [key::Named::Space, key::Named::Select, key::Named::Enter] {
        let pressed = key_event(keyboard::Key::Named(named), None, false);
        let (captured, told) = send_told(&mut window, pressed, mouse::Cursor::Unavailable);
        let released = Event::Keyboard(keyboard::Event::KeyReleased {
            key: keyboard::Key::Named(named),
            modified_key: keyboard::Key::Named(named),
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::default(),
        });
        let (_, after) = send_told(&mut window, released, mouse::Cursor::Unavailable);
        assert!(!captured && told + after == 0, "{named:?}");
    }
    assert_eq!(*chosen.borrow(), vec![1]);
    Ok(())
}

/// What [`pressed_in_colors`] fills a segment in: pressed, pressed and
/// selected, and selected.
const PRESSED_FILLS: [native_theme::Color; 3] = [
    native_theme::Color::new(1.0, 0.0, 0.0, 1.0),
    native_theme::Color::new(0.0, 0.0, 1.0, 1.0),
    native_theme::Color::new(0.0, 1.0, 0.0, 1.0),
];

/// Adwaita with no `button.interaction` stated, its segments filled in
/// [`PRESSED_FILLS`].
fn pressed_in_colors() -> ResolvedTheme {
    use native_theme::{Paint, PartPatch, SegmentedControlRule, ThemePatch};
    let [pressed, both, selected] = PRESSED_FILLS;
    let rule = |states: WidgetState, color| {
        SegmentedControlRule::new()
            .states(states)
            .segment(PartPatch::new().fill(Paint::Solid(color)))
    };
    let patch = ThemePatch::new()
        .segmented_control(rule(WidgetState::PRESSED, pressed))
        .segmented_control(rule(WidgetState::SELECTED, selected))
        .segmented_control(rule(WidgetState::SELECTED | WidgetState::PRESSED, both));
    let mut r = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    r.button.interaction = None;
    r
}

/// Under a theme that states no `button.interaction` a segment held by the
/// pointer is drawn as `segment(PRESSED)` states it, the selected one as
/// `PRESSED` with `SELECTED`, until the release or while the pointer is
/// off it; it is still chosen at the press. It was drawn hovered.
#[test]
fn without_an_interaction_a_held_segment_is_drawn_pressed() -> TestResult {
    use native_theme::Color as Model;
    let [pressed, both, selected] = PRESSED_FILLS;
    let r = pressed_in_colors();
    assert_eq!(r.button.interaction, None);
    let (mut window, chosen) = window_of(&r, 0, true)?;
    let boxes = segments(&window);
    let (Some(first), Some(second)) = (boxes.first(), boxes.get(1)) else {
        return Err("no segments".into());
    };
    let button = mouse::Button::Left;
    let is = |window: &mut Window<'_>, segment: &Rectangle, cursor, color: Model| {
        let shot = window.shot_under(1.0, cursor);
        // Above the label.
        let at = px(window, &shot, segment.center_x(), segment.y + 3.0);
        near(at, to_color(color), 2.0)
    };
    for (i, segment, held) in [(1, second, pressed), (0, first, both)] {
        let over = mouse::Cursor::Available(segment.center());
        let down = Event::Mouse(mouse::Event::ButtonPressed(button));
        assert_eq!(send_told(&mut window, down, over).1, 1, "{i}: the press");
        assert!(is(&mut window, segment, over, held), "{i}: held");
        let off = mouse::Cursor::Available(Point::new(1.0, 1.0));
        assert!(!is(&mut window, segment, off, held), "{i}: held, off it");
        let up = Event::Mouse(mouse::Event::ButtonReleased(button));
        assert_eq!(send_told(&mut window, up, over).1, 0, "{i}: the release");
        assert!(!is(&mut window, segment, over, held), "{i}: let go");
    }
    let away = mouse::Cursor::Unavailable;
    assert!(is(&mut window, first, away, selected), "chosen, at rest");
    assert_eq!(*chosen.borrow(), vec![1, 0]);
    Ok(())
}

/// Presses the second segment of a control of [`pressed_in_colors`] below
/// `above`, lets the button go with the pointer `outside` the control or over
/// the segment, and asserts that the segment, hovered again, is not drawn
/// pressed. Returns whether the release was captured.
fn let_go(above: El<'static>, outside: bool) -> Result<bool, Box<dyn std::error::Error>> {
    let r = pressed_in_colors();
    assert_eq!(r.button.interaction, None);
    let labels = LABELS.iter().map(|t| whole(t)).collect();
    let control: El<'static> = Segmented::new(&r, labels, 0, |_| ())?.into();
    let page: El<'static> = iced_widget::column![above, framed(control, None)].into();
    let mut window = Window::new(page, SIZE)?;
    let segment = (Layout::new(&window.node).children().nth(1))
        .and_then(|framed| framed.children().next())
        .and_then(|control| control.children().nth(1))
        .map(|segment| segment.bounds())
        .ok_or("no second segment")?;
    let over = mouse::Cursor::Available(segment.center());
    let [pressed, ..] = PRESSED_FILLS;
    let is_pressed = |window: &mut Window<'_>| {
        let shot = window.shot_under(1.0, over);
        // Above the label.
        let at = px(window, &shot, segment.center_x(), segment.y + 3.0);
        near(at, to_color(pressed), 2.0)
    };
    let button = mouse::Button::Left;
    let _ = window.event(Event::Mouse(mouse::Event::ButtonPressed(button)), over);
    assert!(is_pressed(&mut window), "held");
    let at = if outside {
        mouse::Cursor::Available(Point::new(segment.center_x(), SIZE.height - 1.0))
    } else {
        over
    };
    let released = window.event(Event::Mouse(mouse::Event::ButtonReleased(button)), at);
    assert!(!is_pressed(&mut window), "drawn pressed after its release");
    Ok(released.captured)
}

/// A segment pressed is let go by a release outside the control too. Ended
/// by a release over it alone, it was drawn pressed whenever the pointer
/// came back.
#[test]
fn a_release_outside_the_control_lets_the_segment_go() -> TestResult {
    let captured = let_go(iced_widget::space().into(), true)?;
    assert!(!captured, "the release does nothing else");
    Ok(())
}

/// A release another widget captures lets the segment go too, as the
/// slider's drag ends at one. Read only where no widget had captured it, it
/// left the segment drawn pressed.
#[test]
fn a_release_another_widget_captures_lets_the_segment_go() -> TestResult {
    let above = El::new(crate::widgets::slider::tests::TakesReleases);
    assert!(let_go(above, false)?, "the widget above takes the release");
    Ok(())
}

/// Presses each segment of a control of `r` of two, the first chosen, on the
/// window's own fill, its labels swatches of their colour, and asserts that,
/// held, it is drawn in the fill and in the label `held` gives for its index:
/// a label over its fill, a fill over the track.
fn assert_held(
    r: &ResolvedTheme,
    at: &str,
    held: impl Fn(usize) -> Option<(Option<Color>, Color)>,
) -> TestResult {
    use crate::widgets::drop_down::tests::over;
    use crate::widgets::text_field::tests::Swatch;
    let ground = (r.colors.window.background.map(to_color)).ok_or("no window")?;
    let track = crate::fill_of(
        &r.segmented_control.track(WidgetState::NONE),
        "segmented_control.track(NONE).fill",
    )?
    .map_or(ground, |fill| over(ground, fill));
    let labels: Vec<El<'static>> = vec![El::new(Swatch(10.0)), El::new(Swatch(10.0))];
    let control: El<'static> = Segmented::new(r, labels, 0, |_| ())?.into();
    let page = iced_widget::container(control)
        .padding(20.0)
        .style(move |_: &Theme| container::Style {
            background: Some(ground.into()),
            ..container::Style::default()
        });
    let mut window = Window::new(page.into(), SIZE)?;
    for (i, segment) in segments(&window).into_iter().enumerate() {
        let (fill, label) = held(i).ok_or("no label")?;
        let fill = fill.map_or(track, |fill| over(track, fill));
        let pointer = mouse::Cursor::Available(segment.center());
        let down = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        assert_eq!(send_told(&mut window, down, pointer).1, 1, "{at}, {i}");
        let shot = window.shot_under(1.0, pointer);
        let (x, y) = (segment.center_x(), segment.center_y());
        // Above the swatch of 10 and inside the margin of 4 windows-11
        // states round a segment 32 high.
        let drawn = px(&window, &shot, x, y - 8.0);
        assert!(
            near(drawn, fill, 2.0),
            "{at}, {i}: {drawn:?}, not the fill {fill:?}"
        );
        let drawn = px(&window, &shot, x, y);
        let label = over(fill, label);
        assert!(
            near(drawn, label, 2.0),
            "{at}, {i}: {drawn:?}, not the label {label:?}"
        );
        let up = Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left));
        let _ = send(&mut window, up, pointer);
    }
    Ok(())
}

/// A segment held by the pointer is lettered in the label its theme states
/// for `PRESSED`, over the fill core resolves for `HOVER` with `PRESSED`:
/// windows-11's muted foreground over its pressed subtle fill, and ios-13's
/// pressed label, which its rules state alone, over the hovered fill; the
/// selected one, whose label both state for `SELECTED`, in that. Without the
/// pressed label a held segment kept its label at rest, and ios-13's lost the
/// hovered fill at the press.
#[test]
fn a_held_segment_shows_its_pressed_label() -> TestResult {
    use native_theme::Color as Model;
    let (windows, ios) = (Preset::Windows11, Preset::Ios13);
    let (light, dark) = (ThemeContext::light(), ThemeContext::dark());
    for (preset, context, label, fill) in [
        (windows, &light, "#0000009e", "#00000006"),
        (windows, &dark, "#ffffffc5", "#ffffff0a"),
        (ios, &light, "#2525284c", "#d1d1d6ff"),
        (ios, &dark, "#dadade8b", "#3a3a3cff"),
    ] {
        let r = native_theme::Theme::preset(preset).resolve(context);
        let at = format!("{preset:?} {:?}", context.scheme);
        let sc = &r.segmented_control;
        let of = |flags: WidgetState| {
            let fill = crate::fill_of(&sc.segment(flags), "segmented_control.segment(..).fill")?;
            Ok::<_, crate::Unmapped>((fill, text_color_of(&sc.label(flags))))
        };
        let (plain, chosen) = (of(HELD)?, of(WidgetState::SELECTED | HELD)?);
        let [label, fill] = [Model::from_hex(label)?, Model::from_hex(fill)?].map(to_color);
        assert_eq!(plain, (Some(fill), Some(label)), "{at}");
        assert_ne!(plain.1, text_color_of(&sc.label(WidgetState::NONE)), "{at}");
        assert_held(&r, &at, |i| {
            let (fill, label) = if i == 0 { chosen } else { plain };
            label.map(|label| (fill, label))
        })?;
    }
    Ok(())
}

/// A theme that states a pressed label for the selected segment too has it
/// held in that, and one that states neither a pressed fill nor a pressed
/// label keeps, held, the hovered fill and the label at rest. Without the
/// pressed labels every one was lettered as at rest.
#[test]
fn a_held_segment_is_lettered_as_its_rules_say() -> TestResult {
    use native_theme::{
        Color as Model, Paint, PartPatch, SegmentedControlRule, TextPatch, ThemePatch,
    };
    let [rest, hovered, chosen, pressed, both] = [
        Model::new(0.0, 0.0, 0.0, 1.0),
        Model::new(1.0, 1.0, 0.0, 1.0),
        Model::new(0.0, 1.0, 1.0, 1.0),
        Model::new(1.0, 0.0, 0.0, 1.0),
        Model::new(0.0, 0.0, 1.0, 1.0),
    ];
    let rule = SegmentedControlRule::new;
    let fill = |color| PartPatch::new().fill(Paint::Solid(color));
    let label = |color| TextPatch::new().color(color);
    // The first rules clear what adwaita states for a state.
    let silent = ThemePatch::new()
        .segmented_control(rule().segment(fill(rest)).label(label(rest)))
        .segmented_control(rule().states(WidgetState::HOVER).segment(fill(hovered)))
        .segmented_control(
            (rule().states(WidgetState::SELECTED))
                .segment(fill(chosen))
                .label(label(rest)),
        );
    let stated = (silent.clone())
        .segmented_control(rule().states(WidgetState::PRESSED).label(label(pressed)))
        .segmented_control(
            (rule().states(WidgetState::SELECTED | WidgetState::PRESSED)).label(label(both)),
        );
    let adwaita = native_theme::Theme::preset(Preset::Adwaita);
    for (at, patch, labels) in [
        ("silent", silent, [rest, rest]),
        ("stated", stated, [both, pressed]),
    ] {
        let mut r = (adwaita.clone().with_patch(patch)).resolve(&ThemeContext::light());
        r.button.interaction = None;
        let fills = [chosen, hovered];
        assert_held(&r, at, |i| {
            let (fill, label) = (fills.get(i)?, labels.get(i)?);
            Some((Some(to_color(*fill)), to_color(*label)))
        })?;
    }
    Ok(())
}

/// The release of Space.
fn space_released() -> Event {
    Event::Keyboard(keyboard::Event::KeyReleased {
        key: keyboard::Key::Named(key::Named::Space),
        modified_key: keyboard::Key::Named(key::Named::Space),
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::default(),
    })
}

/// While Space is held on a focused segment it shows its pressed look; its
/// release chooses it once; Escape, or the focus leaving, while it is held
/// lets it go unchosen (`QAbstractButton`, all-lanes item 8).
#[test]
fn a_held_space_presses_and_escape_or_focus_loss_cancels() -> TestResult {
    let r = kde();
    let space = || key_event(keyboard::Key::Named(key::Named::Space), Some(" "), false);
    let focused = |window: &mut Window<'_>| {
        let _ = send(
            window,
            key_event(keyboard::Key::Named(key::Named::Tab), None, false),
            mouse::Cursor::Unavailable,
        );
        window.focus(ID);
    };
    let (mut window, chosen) = window_of(&r, 3, true)?;
    focused(&mut window);
    let first = *segments(&window).first().ok_or("no segment")?;
    let flags = WidgetState::PRESSED | WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
    let pressed = crate::fill_of(
        &segment_part(&r, flags, GroupPosition::First),
        "segmented_control.segment(PRESSED).fill",
    )?
    .ok_or("no pressed fill")?;
    let rest = crate::fill_of(
        &segment_part(&r, WidgetState::NONE, GroupPosition::First),
        "segmented_control.segment(NONE).fill",
    )?
    .ok_or("no fill")?;
    assert_ne!(pressed, rest);
    let inside = (first.x + 3.0, first.y + 3.0);
    let _ = send(&mut window, space(), mouse::Cursor::Unavailable);
    let shot = window.shot(1.0);
    assert!(
        near(px(&window, &shot, inside.0, inside.1), pressed, 2.0),
        "held"
    );
    let _ = send(&mut window, space_released(), mouse::Cursor::Unavailable);
    assert_eq!(*chosen.borrow(), vec![0], "one choice at the release");
    let shot = window.shot(1.0);
    assert!(
        near(px(&window, &shot, inside.0, inside.1), rest, 2.0),
        "let go"
    );

    let _ = send(&mut window, space(), mouse::Cursor::Unavailable);
    let escape = key_event(keyboard::Key::Named(key::Named::Escape), None, false);
    assert!(
        send(&mut window, escape, mouse::Cursor::Unavailable),
        "Escape taken"
    );
    let _ = send(&mut window, space_released(), mouse::Cursor::Unavailable);
    assert_eq!(chosen.borrow().len(), 1, "Escape cancels");

    let _ = send(&mut window, space(), mouse::Cursor::Unavailable);
    let _ = send(
        &mut window,
        Event::Window(window::Event::Unfocused),
        mouse::Cursor::Unavailable,
    );
    let _ = send(&mut window, space_released(), mouse::Cursor::Unavailable);
    assert_eq!(chosen.borrow().len(), 1, "the focus leaving cancels");
    Ok(())
}

/// Under kde-breeze a segment focused by Tab shows the focus's line, and
/// once the window is made inactive and active again no longer, the focus
/// kept (K949; K1009, a `QToolButton` of a `QButtonGroup`).
#[test]
fn the_window_s_focus_regained_takes_a_segment_s_focus_line() -> TestResult {
    let r = kde();
    let none = mouse::Cursor::Unavailable;
    let (mut window, _) = window_of(&r, 3, true)?;
    let _ = send(
        &mut window,
        key_event(keyboard::Key::Named(key::Named::Tab), None, false),
        none,
    );
    window.focus(ID);
    let first = *segments(&window).first().ok_or("no segment")?;
    let blue = line_color(&segment_part(
        &r,
        WidgetState::FOCUS_VISIBLE,
        GroupPosition::First,
    ))
    .ok_or("no line")?;
    let shot = window.shot(1.0);
    assert!(near(
        px(&window, &shot, first.x, first.center_y()),
        blue,
        2.0
    ));
    for event in [window::Event::Unfocused, window::Event::Focused] {
        let _ = send(&mut window, Event::Window(event), none);
    }
    let shot = window.shot(1.0);
    assert!(
        !near(px(&window, &shot, first.x, first.center_y()), blue, 2.0),
        "the window active again"
    );
    assert_eq!(window.focused(), Some(iced_core::widget::Id::new(ID)));
    Ok(())
}

/// A click on a segment chooses it; in the column two segments share, the
/// later one.
#[test]
fn a_click_chooses_the_later_segment_in_a_shared_column() -> TestResult {
    let r = kde();
    let (mut window, chosen) = window_of(&r, 0, true)?;
    let second = *segments(&window).get(1).ok_or("no segment")?;
    let _ = crate::widgets::drop_down::tests::press(
        &mut window,
        Point::new(second.x + 0.5, second.center_y()),
    );
    assert_eq!(*chosen.borrow(), vec![1]);
    Ok(())
}

/// The ruling on the fill's end in iced's own widgets (2026-12-23, its
/// item 2; kde-more.md K216): a kde-breeze segment, which lays its opaque
/// line outside, ends its fill at the line's inner edge, 1 in, its corners
/// 6 less 1, the line on the box with corners 6, in both schemes, at rest
/// and in every state of a single segment. A guard of what the crate's own
/// segments (kde-breeze states `segment_gap`) already drew with
/// `Look::of`: it passed before the ruling's item 2 too.
#[test]
fn a_segments_fill_ends_at_its_lines_inner_edge() -> TestResult {
    use crate::paint::tests::Recorder;
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(80.0, 30.0));
    let inner = Rectangle::new(Point::new(11.0, 11.0), Size::new(78.0, 28.0));
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let look = segmented_look(&r)?;
        let own = look.own.ok_or("kde-breeze draws its own segments")?;
        let [single, ..] = &own.states;
        let lined = single
            .iter()
            .filter(|segment| segment.look.draws_line() && segment.look.fill().is_some())
            .count();
        assert_eq!(lined, single.len(), "every state fills and lines");
        for (i, segment) in single.iter().enumerate() {
            let mut recorder = Recorder::default();
            paint_part(&mut recorder, bounds, &segment.look);
            let at = format!("{:?}, state {i}", context.scheme);
            assert!(
                recorder.0.iter().any(|(quad, _)| quad.bounds == inner
                    && quad.border.radius == 5.0.into()
                    && quad.border.width == 0.0),
                "{at}: the fill 1 in: {:?}",
                recorder.0
            );
            assert!(
                recorder.0.iter().any(|(quad, _)| quad.bounds == bounds
                    && quad.border.width == 1.0
                    && quad.border.radius == 6.0.into()),
                "{at}: the line on the box: {:?}",
                recorder.0
            );
        }
    }
    Ok(())
}

/// Without a gap the control is today's: the track's padding and line
/// round the segments, the separators between them.
#[test]
fn without_a_gap_the_control_is_as_today() -> TestResult {
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.segmented_control.segment_gap = None;
    let look = segmented_look(&r)?;
    let (window, _) = window_of(&r, 0, true)?;
    let s = segments(&window);
    let control = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no control")?
        .bounds();
    let (Some(first), Some(second)) = (s.first(), s.get(1)) else {
        return Err("no segments".into());
    };
    let frame = look.track.frame;
    assert_eq!(first.x, control.x + frame.left);
    assert_eq!(first.y, control.y + frame.top);
    assert_eq!(second.x, first.x + first.width + look.track.separator);
    let sum: f32 = s.iter().map(|s| s.width).sum();
    let gaps = s.len().saturating_sub(1) as f32 * look.track.separator;
    assert_eq!(control.width, sum + gaps + frame.x());
    Ok(())
}

/// A theme that states a gap and a track (GNOME's, Windows') has the
/// segments the gap apart inside the track's padding, the track behind them,
/// faded with them where disabled; kde-breeze's, which draws nothing, stays
/// undrawn. Without it a stated gap lost the track.
#[test]
fn a_stated_gap_keeps_the_track() -> TestResult {
    assert_eq!(
        segmented_look(&kde())?.own.and_then(|own| own.track),
        None,
        "kde-breeze draws no track"
    );
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.segmented_control.segment_gap = Some(3.0);
    let look = segmented_look(&r)?;
    let [track, off] = (look.own.as_ref())
        .and_then(|own| own.track.clone())
        .ok_or("no track")?;
    assert!(track.draws());
    let opacity = (r.segmented_control.disabled_opacity).ok_or("no opacity")?;
    let window = crate::to_color(r.colors.window.background.ok_or("no window")?);
    assert_eq!(off, track.clone().faded_over(window, opacity));
    let (window, _) = window_of(&r, 0, true)?;
    let s = segments(&window);
    let control = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no control")?
        .bounds();
    let (Some(first), Some(second)) = (s.first(), s.get(1)) else {
        return Err("no segments".into());
    };
    let frame = look.track.frame;
    assert!(frame.left > 0.0);
    assert_eq!(first.x, control.x + frame.left);
    assert_eq!(second.x, first.x + first.width + 3.0);
    Ok(())
}

/// Today's separators at a scale below 1, where one is narrower than a
/// pixel, are one physical pixel each in their whole colour, wherever the
/// control lies, whichever segment is chosen, in both directions: no
/// segment's fill covers one.
#[test]
fn a_separator_below_a_pixel_is_not_covered() -> TestResult {
    use native_theme::{Direction, Paint, PartPatch, SegmentedControlRule, ThemePatch};
    let red = Paint::solid(native_theme::Color::rgb(1.0, 0.0, 0.0));
    let patch = ThemePatch::new()
        .segmented_control(SegmentedControlRule::new().separator(PartPatch::new().fill(red)));
    let scale = 0.8_f32;
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut r = native_theme::Theme::preset(Preset::Adwaita)
            .with_patch(patch.clone())
            .resolve(&ThemeContext::light().with_direction(direction));
        r.segmented_control.segment_gap = None;
        r.segmented_control.separator_width = 1.0;
        for selected in 0..LABELS.len() {
            for step in 0..8_u8 {
                let left = 20.0 + f32::from(step) / 4.0;
                let labels = LABELS.iter().map(|t| whole(t)).collect();
                let control: El<'static> = Segmented::new(&r, labels, selected, |_| {})?.into();
                let placed = iced_widget::container(control)
                    .padding(iced_core::Padding::new(20.0).left(left));
                let mut window =
                    Window::new(crate::widgets::window_scale(Some(scale), placed), SIZE)?;
                let shot = window.shot(scale);
                let width = (SIZE.width * scale) as u32;
                let height = (SIZE.height * scale) as u32;
                let reds = |y: u32| {
                    (0..width)
                        .filter(|x| {
                            let at = window.pixel(&shot, scale, *x, y);
                            matches!(at, Some([r, g, b]) if r > 250 && g < 5 && b < 5)
                        })
                        .count()
                };
                // Every row that shows one separator shows them all: beside a
                // segment's rounded corner its fill covers nothing.
                let rows: Vec<usize> = (0..height).map(reds).filter(|n| *n > 0).collect();
                let what = format!("{direction:?}, {selected} chosen, {left} from the left");
                assert!(!rows.is_empty(), "{what}");
                assert!(
                    rows.iter().all(|n| *n == LABELS.len() - 1),
                    "{what}: {rows:?}"
                );
            }
        }
    }
    Ok(())
}

/// Today's track of `r`, enabled, as the control draws it.
fn track_of(r: &ResolvedTheme) -> Mapped<Look> {
    let track = r.segmented_control.track(WidgetState::NONE);
    Ok(track_look(
        &crate::styles::segmented_control(r, false)?(&iced_core::Theme::Light),
        Parts::of(r)?.track_shadows(false),
        &Form::of(&track),
    ))
}

/// Today's track keeps the gradient the theme fills it with. It was painted
/// in the colour halfway along.
#[test]
fn todays_track_keeps_its_gradient() -> TestResult {
    use iced_core::{Background, Color};
    use native_theme::{PaintLayer, PartPatch, SegmentedControlRule, ThemePatch};
    let stops = [(0.0, 0.2), (1.0, 0.8)].map(|(offset, grey)| native_theme::GradientStop {
        offset,
        color: native_theme::Color::new(grey, grey, grey, 1.0),
    });
    let down = native_theme::Paint::layers(vec![PaintLayer::LinearGradient {
        angle_deg: 180.0,
        stops: Arc::from(stops),
        blend: Default::default(),
    }]);
    let track = PartPatch::new().fill(down);
    let patch = ThemePatch::new().segmented_control(SegmentedControlRule::new().track(track));
    let r = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let Some(Background::Gradient(iced_core::Gradient::Linear(drawn))) = track_of(&r)?.background()
    else {
        return Err("a track of one colour".into());
    };
    let drawn: Vec<Color> = (drawn.stops.iter().flatten()).map(|s| s.color).collect();
    let want = [0.2, 0.8].map(|grey| Color::from_rgb(grey, grey, grey));
    assert_eq!(drawn, want);
    Ok(())
}

/// The bottom line of its own of today's track fades over the window with a
/// disabled control, as its fill does. It was drawn at full strength where
/// it is wider than the others, and in their colour where it is not.
#[test]
fn todays_disabled_track_fades_its_sides() -> TestResult {
    use crate::toolkit::styles::faded_as_one;
    use native_theme::{
        Paint, PartPatch, SegmentedControlRule, StrokeAlign, StrokeSide, ThemePatch,
    };
    let blue = native_theme::Color::new(0.0, 0.0, 1.0, 1.0);
    let side = |width, color| StrokeSide {
        width,
        paint: Paint::Solid(color),
    };
    let thin = side(1.0, native_theme::Color::new(0.0, 1.0, 0.0, 1.0));
    for bottom in [2.0, 1.0] {
        let stroke = Stroke::sides(
            thin.clone(),
            thin.clone(),
            side(bottom, blue),
            thin.clone(),
            StrokeAlign::Inside,
        );
        let track = PartPatch::new()
            .fill(Paint::Solid(native_theme::Color::WHITE))
            .stroke(stroke);
        let patch = ThemePatch::new().segmented_control(SegmentedControlRule::new().track(track));
        let mut r = native_theme::Theme::preset(Preset::Adwaita)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        r.segmented_control.disabled_opacity = Some(0.5);
        let window = r
            .colors
            .window
            .background
            .map(to_color)
            .ok_or("no window")?;
        let faded = faded_as_one(window, window, to_color(blue), 0.5);
        for (enabled, want) in [(true, to_color(blue)), (false, faded)] {
            let labels = LABELS.iter().map(|t| whole(t)).collect();
            let control = Segmented::new(&r, labels, 0, |_| {})?.enabled(enabled);
            let placed = crate::widgets::window_scale(Some(1.0), framed(control, None));
            let mut drawn = Window::new(placed, SIZE)?;
            let bounds = (Layout::new(&drawn.node).children().next())
                .map(|control| control.bounds())
                .ok_or("no control")?;
            let shot = drawn.shot(1.0);
            let foot = px(
                &drawn,
                &shot,
                bounds.center_x(),
                bounds.y + bounds.height - 0.5,
            );
            assert!(
                near(foot, want, 2.0),
                "{bottom}, enabled {enabled}: {foot:?}, not {want:?}"
            );
        }
    }
    Ok(())
}

/// Today's track draws every shadow layer of `segmented_control.track` as
/// stated, of which iced's `Shadow` holds the first outer one without its
/// spread: under every preset, light and dark, and under adwaita given an
/// inner layer and an outer one of spread 3; with no layer it draws no
/// shadow.
#[test]
fn todays_track_keeps_its_shadow_layers() -> TestResult {
    use native_theme::{PartPatch, SegmentedControlRule, ShadowLayer, ThemePatch};
    let layer = |inset| ShadowLayer {
        offset_x: 1.0,
        offset_y: 2.0,
        blur: 8.0,
        spread: 3.0,
        color: native_theme::Color::new(0.0, 0.0, 0.0, 0.3),
        inset,
    };
    let patched = native_theme::Theme::preset(Preset::Adwaita)
        .with_patch(
            ThemePatch::new().segmented_control(SegmentedControlRule::new().track(
                PartPatch::new().shadows(Some(std::sync::Arc::from([layer(true), layer(false)]))),
            )),
        )
        .resolve(&ThemeContext::light());
    let mut themes = vec![("patched adwaita".to_owned(), patched.clone())];
    for &preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&context);
            themes.push((format!("{preset:?}"), r));
        }
    }
    for (name, r) in &themes {
        let stated = r.segmented_control.track(WidgetState::NONE).shadows;
        let stated = stated.unwrap_or_else(|| Arc::from([]));
        assert_eq!(track_of(r)?.shadows(), stated, "{name}");
    }
    assert_eq!(*track_of(&patched)?.shadows(), [layer(true), layer(false)]);
    Ok(())
}

/// Under no raster rule the track's fill and line are iced's one quad of its
/// style, under every preset.
#[test]
fn todays_tracks_fill_and_line_are_iceds_one_quad() -> TestResult {
    use crate::paint::tests::Recorder;
    let edge = Rectangle::new(Point::new(3.0, 3.0), Size::new(90.0, 30.0));
    let mut seen = 0;
    for preset in Preset::ALL.iter().copied() {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&context);
            let style = crate::styles::segmented_control(&r, false)?(&iced_core::Theme::Light);
            let line = style.border;
            if line.width == 0.0 || style.background == Some(line.color.into()) {
                continue;
            }
            seen += 1;
            let mut recorder = Recorder::default();
            paint_part(&mut recorder, edge, &track_of(&r)?);
            let one = (recorder.0.iter())
                .filter(|(quad, fill)| {
                    quad.bounds == edge
                        && (quad.border.width, quad.border.color) == (line.width, line.color)
                        && Some(*fill) == style.background
                })
                .count();
            assert_eq!(one, 1, "{preset:?} {:?}: {:?}", context.scheme, recorder.0);
        }
    }
    assert!(seen > 0, "a preset lines the track");
    Ok(())
}

/// Under a theme whose segments stand on their own (kde-breeze) and under one
/// that draws today's control (adwaita) a segment goes along its transition
/// to its fill under the pointer and to the chosen one's, asking for frames
/// until it stands; one that states that it has no fades changes at once, and
/// so does each where one is taken out of the control. Without the code each
/// fill is whole in the first frame.
#[test]
fn a_segment_goes_along_its_transition() -> TestResult {
    use crate::widgets::text_field::tests::{Timed, assert_between};
    use native_theme::{Paint, PartPatch, SegmentedControlRule, ThemePatch, Timing, Transition};
    let transition = Transition {
        duration_ms: 100,
        delay_ms: 0,
        timing: Timing::Linear,
    };
    let themed = |preset, still: bool| {
        let rule = |states: WidgetState, r, g, b| {
            let part = PartPatch::new()
                .fill(Paint::Solid(native_theme::Color::rgb(r, g, b)))
                .transition(Some(transition));
            let part = if still { part.fades(None) } else { part };
            SegmentedControlRule::new().states(states).segment(part)
        };
        let patch = ThemePatch::new()
            .segmented_control(rule(WidgetState::NONE, 0.0, 0.0, 0.0))
            .segmented_control(rule(WidgetState::HOVER, 1.0, 0.0, 0.0))
            .segmented_control(rule(WidgetState::SELECTED, 0.0, 0.0, 1.0));
        native_theme::Theme::preset(preset)
            .with_patch(patch)
            .resolve(&ThemeContext::light())
    };
    let control = |r: &ResolvedTheme, selected| -> Result<El<'static>, crate::Unmapped> {
        let labels = LABELS.iter().map(|t| whole(t)).collect();
        Ok(framed(Segmented::new(r, labels, selected, |_| ())?, None))
    };
    let without_the_first = |r: &ResolvedTheme, selected| -> Result<El<'static>, crate::Unmapped> {
        let labels = LABELS.iter().skip(1).map(|t| whole(t)).collect();
        Ok(framed(Segmented::new(r, labels, selected, |_| ())?, None))
    };
    let away = mouse::Cursor::Unavailable;
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        let r = themed(preset, false);
        let mut t = Timed::new(control(&r, 0)?, SIZE)?;
        let boxes = segments(&t.window);
        let (Some(first), Some(second)) = (boxes.first(), boxes.get(1)) else {
            return Err("no segments".into());
        };
        // Above the label.
        let inside = |b: &Rectangle| (b.center_x() as u32, b.y as u32 + 4);
        let (first, over) = (inside(first), mouse::Cursor::Available(second.center()));
        let second = inside(second);
        let what = format!("{preset:?}");
        let [black, red, blue] = [[0, 0, 0], [255, 0, 0], [0, 0, 255]];
        assert_between(t.at(0, away).px(second), black, black, 0.0, &what);
        assert!(!t.redraw, "{what}: at rest");
        assert_between(t.at(100, over).px(second), black, red, 0.0, &what);
        assert!(t.redraw, "{what}: on its way");
        assert_between(t.at(150, over).px(second), black, red, 0.5, &what);
        assert_between(t.at(200, over).px(second), black, red, 1.0, &what);
        assert!(!t.redraw, "{what}: there");
        let _ = t.at(300, away);
        let _ = t.at(500, away);
        t.window.rebuild(control(&r, 1)?);
        let _ = t.at(600, away);
        assert_between(t.at(625, away).px(second), black, blue, 0.25, &what);
        assert_between(t.px(first), blue, black, 0.25, &what);

        // The chosen last segment stays chosen as the first is taken out,
        // and stands at another's place.
        let mut t = Timed::new(control(&r, 2)?, SIZE)?;
        let _ = t.at(0, away);
        t.window.rebuild(without_the_first(&r, 1)?);
        let what = format!("{what}, one taken out");
        assert_between(t.at(100, away).px(second), blue, blue, 0.0, &what);
        assert!(!t.redraw, "{what}");

        let mut t = Timed::new(control(&themed(preset, true), 0)?, SIZE)?;
        let _ = t.at(0, away);
        assert_between(t.at(100, over).px(second), black, red, 1.0, &what);
        assert!(!t.redraw, "{what}: at once");
    }
    Ok(())
}

/// A segment focused under kde-breeze keeps no focus through a theme that
/// states no `button.interaction`.
#[test]
fn a_theme_without_an_interaction_clears_the_segments_focus() -> TestResult {
    crate::widgets::text_field::tests::assert_no_interaction_clears_the_focus(
        "the segments",
        SIZE,
        |r| {
            let control = Segmented::new(r, LABELS.iter().map(|t| whole(t)).collect(), 0, |_| ())?
                .id(widget::Id::new(ID));
            Ok(framed(control, None))
        },
    )
}
