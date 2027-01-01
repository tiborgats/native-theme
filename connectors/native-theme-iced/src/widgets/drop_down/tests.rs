use std::cell::RefCell;
use std::rc::Rc;

use iced::advanced::renderer::Headless as _;
use iced_core::keyboard::key;
use iced_core::text::{Paragraph as _, Renderer as _};
use iced_core::time::{Duration, Instant};
use iced_core::{Renderer as _, clipboard};
use iced_test::runtime::user_interface::{Cache, UserInterface};
use native_theme::{ComboBoxRule, Direction, Edges, PartPatch, Preset, ThemeContext, ThemePatch};

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Timed, Window, kde, renderer};
use crate::widgets::{Button, ButtonKind, Dialog};

mod chosen;
mod fading;
mod frame;
mod icons;
mod linger;
mod rule;
mod unroll;
mod winui;

const ID: &str = "drop-down";
/// A window that holds the drop-down 20 in from its top left corner.
pub(crate) const SIZE: Size = Size::new(400.0, 400.0);

pub(crate) type Picked = Rc<RefCell<Vec<String>>>;
type Paragraph = <iced::Renderer as text::Renderer>::Paragraph;

/// `count` options, "Option 1" and on.
fn options(count: usize) -> Vec<String> {
    (1..=count).map(|n| format!("Option {n}")).collect()
}

/// A drop-down of `r` over `options` showing `selected`, each option taken
/// kept in `picked`.
fn drop_down<'a>(
    r: &ResolvedTheme,
    options: &'a [String],
    selected: Option<&String>,
    picked: &Picked,
) -> Mapped<DropDown<'a, String, (), iced::Renderer>> {
    let picked = Rc::clone(picked);
    Ok(DropDown::new(r, options, selected, move |option| {
        picked.borrow_mut().push(option);
    })?
    .id(ID))
}

/// kde-breeze light in a general font of `points`.
pub(crate) fn kde_at_points(points: f32) -> ResolvedTheme {
    kde_at_points_with(points, native_theme::ThemePatch::new())
}

/// [`kde_at_points`] with `patch` laid over it.
fn kde_at_points_with(points: f32, patch: native_theme::ThemePatch) -> ResolvedTheme {
    use native_theme::{FontSize, OsFont, SystemOverrides};
    let mut system = SystemOverrides::default();
    system.ui_font = Some(OsFont::new(
        None,
        Some(FontSize::Pt(points)),
        None,
        None,
        None,
    ));
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(system)
        .with_patch(patch)
        .resolve(&ThemeContext::light())
}

/// K254's heights of a `QComboBox`, editable or not, at 7, 8, 9, 10, 10.5,
/// 11, 12, 13.5 and 14 pt: max(ceil(float font height) + 2, 20) + 12.
pub(crate) const K254: [(f32, f32); 9] = [
    (7.0, 32.0),
    (8.0, 32.0),
    (9.0, 32.0),
    (10.0, 32.0),
    (10.5, 34.0),
    (11.0, 35.0),
    (12.0, 36.0),
    (13.5, 39.0),
    (14.0, 40.0),
];

/// K254, K250: a plain `QComboBox` is h high at 7 to 14 pt (32 up to 10
/// pt, 40 at 14), its frame h - 2 drawn 1 inside the widget at every side.
/// kde-breeze states `combo_box.field`'s margin of 1 a side: the
/// drop-down's box is h high and 2 wider than its field, which is h - 2
/// high and stands 1 inside it.
#[test]
fn a_drop_down_is_as_high_as_k254_from_7_to_14_pt() -> TestResult {
    let mut wrong = Vec::new();
    for (points, widget) in K254 {
        let r = kde_at_points(points);
        let rows = options(3);
        let picked = Picked::default();
        let window = Window::new(framed(drop_down(&r, &rows, None, &picked)?, None), SIZE)?;
        let at = field(&window).ok_or("no field")?;
        let drawn = drawn_field(&window, &r).ok_or("no field")?;
        let inside = Rectangle {
            x: at.x + 1.0,
            y: at.y + 1.0,
            width: at.width - 2.0,
            height: widget - 2.0,
        };
        if at.height != widget || drawn != inside {
            wrong.push(format!(
                "{points} pt: the box {at:?}, the field {drawn:?}; not {widget} high, \
                 the field {inside:?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// K254, K250 at 10 pt, drawn: the box's row 0 and column 0 are the
/// window's ground, as beside the box; its row 1 and column 1 the field's
/// line; the whole box takes the pointer, a press in the margin opening the
/// list; the list hangs from the field (kde-breeze's `combo_box.list`
/// margin, -1 at the sides and 0 on top, counts from the field): from the
/// box's left edge to its right one, from the field's foot, the box's last
/// row.
#[test]
fn a_drop_downs_box_is_k254s_widget_its_field_1_inside() -> TestResult {
    let r = kde_at_points(10.0);
    let line = match &r.combo_box.field(WidgetState::NONE).stroke {
        native_theme::Stroke::Uniform { color, .. } => crate::to_color(*color),
        _ => return Err("no uniform line".into()),
    };
    let rows = options(3);
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(&r, &rows, None, &picked)?, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let pixels = shot(&mut window);
    let ground = px(&pixels, at.x - 2.0, at.center_y());
    assert!(ground.is_some(), "the ground beside the box");
    let (middle_x, middle_y) = (at.center_x(), at.center_y());
    assert_eq!(px(&pixels, middle_x, at.y), ground, "row 0 is the ground");
    assert_eq!(
        px(&pixels, at.x, middle_y),
        ground,
        "column 0 is the ground"
    );
    assert!(
        near(px(&pixels, middle_x, at.y + 1.0), line, 2.0),
        "row 1 is the field's line: {:?}",
        px(&pixels, middle_x, at.y + 1.0)
    );
    assert!(
        near(px(&pixels, at.x + 1.0, middle_y), line, 2.0),
        "column 1 is the field's line: {:?}",
        px(&pixels, at.x + 1.0, middle_y)
    );
    assert!(
        press(&mut window, Point::new(at.x + 0.5, middle_y)),
        "the margin takes the pointer"
    );
    let (panel, _) = list(&mut window).ok_or("a press in the margin opens no list")?;
    assert_eq!(
        (panel.x, panel.width, panel.y),
        (at.x, at.width, at.y + at.height - 1.0),
        "the list from the field"
    );
    Ok(())
}

/// Under kde-breeze in a font that is not installed, whose texts Qt's
/// measure is not read from, the open list, a popup on whole pixels, still
/// ends where its field does, at both sides, in both directions: the field
/// is whole pixels wide whatever its texts.
#[test]
fn the_list_ends_with_its_field_in_a_font_not_installed() -> TestResult {
    use native_theme::{FontSize, OsFont, SystemOverrides};
    let mut checked = 0;
    for direction in [Direction::Ltr, Direction::Rtl] {
        for points in [9.0, 10.0, 11.5] {
            let mut system = SystemOverrides::default();
            system.ui_font = Some(OsFont::new(
                Some("No Such Family 0.8.3".into()),
                Some(FontSize::Pt(points)),
                None,
                None,
                None,
            ));
            let r = native_theme::Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(system)
                .resolve(&ThemeContext::light().with_direction(direction));
            for widest in ["Option 1", "A wider option", "Wolf, ill"] {
                let rows = vec!["Echo".to_owned(), widest.to_owned()];
                let picked = Picked::default();
                let mut window =
                    Window::new(framed(drop_down(&r, &rows, None, &picked)?, None), SIZE)?;
                // The face that stands in may be one Qt's measure is read
                // from: none was, of either row or the empty placeholder.
                state_mut::<State<Paragraph>>(&mut window.tree)
                    .ok_or("no state")?
                    .widths = vec![Some(None); 3];
                window.relayout();
                let at = field(&window).ok_or("no field")?;
                let what = format!("{direction:?}, {points} pt, {widest:?}");
                assert_eq!(at.width.fract(), 0.0, "{what}: {at:?}");
                assert!(press(&mut window, at.center()), "{what}");
                let (panel, _) = list(&mut window).ok_or("no list")?;
                assert_eq!((panel.x, panel.width), (at.x, at.width), "{what}");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 18);
    Ok(())
}

/// `element` 20 in from the window's top left corner, or `foot` from its
/// foot where given.
pub(crate) fn framed<'a>(element: impl Into<El<'a>>, foot: Option<f32>) -> El<'a> {
    let base = iced_widget::container(element.into()).padding(20.0);
    match foot {
        Some(foot) => base
            .padding(Padding {
                bottom: foot,
                ..Padding::new(20.0)
            })
            .height(Length::Fill)
            .align_y(alignment::Vertical::Bottom)
            .into(),
        None => base.into(),
    }
}

/// The drop-down's field in the window: the container's child.
pub(crate) fn field(window: &Window<'_>) -> Option<Rectangle> {
    Layout::new(&window.node)
        .children()
        .next()
        .map(|child| child.bounds())
}

/// The field a drop-down of `r` draws in the window: its box
/// ([`field`]) less `combo_box.field(NONE).margin`.
pub(crate) fn drawn_field(window: &Window<'_>, r: &ResolvedTheme) -> Option<Rectangle> {
    let margin = field_margin(r).ok()?;
    field(window).map(|at| at.shrink(margin))
}

/// A box narrower or lower than its margins leave no field: none wide or
/// high, never a negative size.
#[test]
fn a_field_in_too_small_a_box_is_empty() {
    let margin = Padding::new(1.0);
    let small = Rectangle::new(Point::new(5.0, 5.0), Size::new(1.0, 3.0));
    assert_eq!(
        field_in(small, margin),
        Rectangle::new(Point::new(6.0, 6.0), Size::new(0.0, 1.0))
    );
    let room = Rectangle::new(Point::new(5.0, 5.0), Size::new(10.0, 4.0));
    assert_eq!(field_in(room, margin), room.shrink(margin));
}

/// The open list's panel and its scroll area, laid out over the window;
/// `None` while the list is closed.
pub(crate) fn list(window: &mut Window<'_>) -> Option<(Rectangle, Rectangle)> {
    let viewport = Rectangle::with_size(window.size);
    let mut overlay = window.element.as_widget_mut().overlay(
        &mut window.tree,
        Layout::new(&window.node),
        &window.renderer,
        &viewport,
        Vector::ZERO,
    )?;
    let node = overlay
        .as_overlay_mut()
        .layout(&window.renderer, window.size);
    let layout = Layout::new(&node);
    let area = layout.children().next()?.bounds();
    Some((layout.bounds(), area))
}

/// `event` as iced's runtime hands it: to the open list first, and to the
/// window's widgets where the list does not capture it, the pointer
/// unavailable to them while it is over the list. Lays the window out again
/// where the event asked. Whether it was captured.
pub(crate) fn send(window: &mut Window<'_>, event: Event, cursor: mouse::Cursor) -> bool {
    send_told(window, event, cursor).0
}

/// [`send`], and how many messages the list and the window's widgets
/// published.
pub(crate) fn send_told(
    window: &mut Window<'_>,
    event: Event,
    cursor: mouse::Cursor,
) -> (bool, usize) {
    let viewport = Rectangle::with_size(window.size);
    let mut messages: Vec<()> = Vec::new();
    let mut shell = Shell::new(&mut messages);
    let mut over_list = false;
    if let Some(mut overlay) = window.element.as_widget_mut().overlay(
        &mut window.tree,
        Layout::new(&window.node),
        &window.renderer,
        &viewport,
        Vector::ZERO,
    ) {
        let node = overlay
            .as_overlay_mut()
            .layout(&window.renderer, window.size);
        over_list =
            overlay
                .as_overlay()
                .mouse_interaction(Layout::new(&node), cursor, &window.renderer)
                != mouse::Interaction::None;
        overlay.as_overlay_mut().update(
            &event,
            Layout::new(&node),
            cursor,
            &window.renderer,
            &mut clipboard::Null,
            &mut shell,
        );
    }
    let captured = shell.is_event_captured();
    let invalid = shell.is_layout_invalid();
    let told = messages.len();
    if captured {
        if invalid {
            window.relayout();
        }
        return (true, told);
    }
    let base = if over_list {
        mouse::Cursor::Unavailable
    } else {
        cursor
    };
    let handled = window.event(event, base);
    if invalid || handled.layout_invalid {
        window.relayout();
    }
    (handled.captured, told.saturating_add(handled.published))
}

pub(crate) fn press(window: &mut Window<'_>, at: Point) -> bool {
    let cursor = mouse::Cursor::Available(at);
    let _ = send(
        window,
        Event::Mouse(mouse::Event::CursorMoved { position: at }),
        cursor,
    );
    let captured = send(
        window,
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        cursor,
    );
    let _ = send(
        window,
        Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        cursor,
    );
    captured
}

pub(crate) fn key_event(key: keyboard::Key, text: Option<&str>, repeat: bool) -> Event {
    held_key(key, text, repeat, keyboard::Modifiers::default())
}

/// The press of `key` (its text `text`) with `modifiers` held.
pub(crate) fn held_key(
    key: keyboard::Key,
    text: Option<&str>,
    repeat: bool,
    modifiers: keyboard::Modifiers,
) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers,
        text: text.map(Into::into),
        repeat,
    })
}

/// A drop-down's placeholder is `combo_box.placeholder`'s colour
/// (kde-breeze #707d8a light, #a1a9b1 dark, K820), else
/// `input.placeholder`'s (an editable box's field: the combo box's tests).
#[test]
fn the_placeholder_is_the_combo_boxs() -> TestResult {
    for (context, hex) in [
        (ThemeContext::light(), (0x70, 0x7d, 0x8a)),
        (ThemeContext::dark(), (0xa1, 0xa9, 0xb1)),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let want = crate::to_color(native_theme::Color::from_srgb8(hex.0, hex.1, hex.2, 0xff));
        let [[[rest, ..], ..], ..] = drop_down_look(&r)?.states;
        assert_eq!(rest.placeholder, Some(want));
    }
    let mut r = kde();
    r.combo_box = native_theme::Theme::preset(Preset::Material3)
        .resolve(&ThemeContext::light())
        .combo_box;
    assert!(crate::text_color_of(&r.combo_box.placeholder(WidgetState::NONE)).is_none());
    let [[[rest, ..], ..], ..] = drop_down_look(&r)?.states;
    assert_eq!(
        rest.placeholder,
        crate::text_color_of(&r.input.placeholder(WidgetState::NONE))
    );
    Ok(())
}

/// A disabled drop-down's placeholder is the colour kde-breeze states for
/// it (kde-more.md K896), not the enabled one's.
#[test]
fn a_disabled_placeholder_is_the_stated_one() -> TestResult {
    for (context, hex) in [
        (ThemeContext::light(), (0xc2, 0xc8, 0xce)),
        (ThemeContext::dark(), (0x42, 0x46, 0x4a)),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let want = crate::to_color(native_theme::Color::from_srgb8(hex.0, hex.1, hex.2, 0xff));
        let look = drop_down_look(&r)?;
        let off = look
            .field(false, false, 0, 0, None)
            .ok_or("no disabled look")?;
        assert_eq!(off.placeholder, Some(want));
    }
    Ok(())
}

/// Pressed, a drop-down's placeholder is the colour windows-11 states for
/// it, and with the keyboard's focus the one at rest again (windows.md
/// E137). Without the code it is the one at rest under every press.
#[test]
fn a_pressed_placeholder_is_the_stated_one() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let look = drop_down_look(&r)?;
    let drawn = |pointer: usize, focus: usize| {
        let field = look.field(true, false, pointer, focus, None);
        field.and_then(|field| field.placeholder)
    };
    let rest = crate::text_color_of(&r.combo_box.placeholder(WidgetState::NONE));
    let pressed = crate::text_color_of(&r.combo_box.placeholder(WidgetState::PRESSED));
    assert!(pressed.is_some() && pressed != rest, "{pressed:?}");
    assert_eq!(drawn(0, 0), rest);
    assert_eq!(drawn(2, 0), pressed);
    assert_eq!(drawn(2, 1), pressed);
    assert_eq!(drawn(2, 2), rest);
    Ok(())
}

/// K197: a closed combo box's line changes in one frame each way, as
/// Breeze's (`combo_box.field` states no fades and a transition of 0 ms).
#[test]
fn the_combo_box_line_changes_at_once() -> TestResult {
    let r = kde();
    let choices = options(3);
    let element = framed(drop_down(&r, &choices, None, &Rc::default())?, None);
    let mut t = Timed::new(element, SIZE)?;
    let field = drawn_field(&t.window, &r).ok_or("no field")?;
    let line = (field.x as u32, field.center_y() as u32);
    let none = mouse::Cursor::Unavailable;
    let over = mouse::Cursor::Available(field.center());
    let rest = t.at(0, none).px(line);
    let hovered = t.at(100, over).px(line);
    assert_ne!(hovered, rest);
    assert!(!t.redraw);
    assert_eq!(t.at(300, over).px(line), hovered);
    assert_eq!(t.at(400, none).px(line), rest);
    assert!(!t.redraw);
    Ok(())
}

/// The frame at `at` with the pointer away, sent as iced's runtime sends
/// it, and the window drawn as it leaves it.
pub(crate) fn frame(window: &mut Window<'_>, at: Instant) -> Vec<u8> {
    let redraw = Event::Window(window::Event::RedrawRequested(at));
    let _ = send(window, redraw, mouse::Cursor::Unavailable);
    drawn(window, mouse::Cursor::Unavailable)
}

/// What `shot`, of a window `SIZE` large, draws off white in `area`, summed
/// over the pixels and the channels.
fn ink_in(shot: &[u8], area: Rectangle) -> f32 {
    let width = SIZE.width as usize;
    shot.as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|(i, _)| area.contains(Point::new((i % width) as f32, (i / width) as f32)))
        .flat_map(|(_, pixel)| pixel.iter().take(3))
        .map(|c| 255.0 - f32::from(*c))
        .sum()
}

/// kde-breeze's list comes in over 150 ms, evenly, from its first frame on
/// (K59): half the alpha at 75 ms of its panel, its current row, its rows'
/// text and its scroll bar. In dark, where the panel itself is seen.
#[test]
fn the_list_fades_in() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let all = options(12);
    let element = framed(drop_down(&r, &all, all.first(), &Rc::default())?, None);
    let mut window = Window::new(element, SIZE)?;
    let at = field(&window).ok_or("no field")?;
    assert!(press(&mut window, at.center()));
    let (panel, _) = list(&mut window).ok_or("the list is closed")?;
    // The list below the field's own line.
    let below = Rectangle {
        y: panel.y + 1.0,
        height: panel.height - 1.0,
        ..panel
    };
    let start = Instant::now();
    let ms = |ms| start + Duration::from_millis(ms);
    let first = frame(&mut window, ms(0));
    assert_eq!(ink_in(&first, below), 0.0, "drawn in its first frame");
    let half = frame(&mut window, ms(75));
    let whole = frame(&mut window, ms(150));
    let row = |n: f32| panel.y + 30.0 * n + 15.0;
    let letter = (0..60)
        .map(|x| (panel.x + 8.0 + x as f32, row(1.0)))
        .filter_map(|at| px(&whole, at.0, at.1).map(|[red, ..]| (red, at)))
        .max_by_key(|(red, _)| *red)
        .map(|(_, at)| at)
        .ok_or("no letter")?;
    let under = px(&whole, panel.center_x(), row(1.0)).ok_or("no panel")?;
    for (what, (x, y)) in [
        ("a row", (panel.center_x(), row(1.0))),
        ("the current row", (panel.center_x(), row(0.0))),
        ("a letter", letter),
        ("the scroll bar", (panel.x + panel.width - 6.0, row(0.0))),
    ] {
        let got = px(&half, x, y).ok_or("no pixel")?;
        let end = px(&whole, x, y).ok_or("no pixel")?;
        for ((got, end), under) in got.into_iter().zip(end).zip(under) {
            // Half the panel over the window's white, and half of what
            // lies on the panel over that: an opaque ink gives the lower
            // value, one as good as clear the upper.
            let (got, end, under) = (f32::from(got), f32::from(end), f32::from(under));
            let panel = (255.0 + under) / 2.0;
            let opaque = (panel + end) / 2.0;
            let clear = panel + (end - under) / 2.0;
            let want = match what {
                "a row" => panel..=panel,
                "a letter" => opaque..=opaque,
                _ => opaque..=clear,
            };
            assert!(
                (want.start() - 4.0..=want.end() + 4.0).contains(&got),
                "{what}: {got}, not {want:?}"
            );
        }
    }
    Ok(())
}

/// kde-breeze's list leaves over 600 ms by `QuartOut` (K59): at 300 ms it
/// is drawn at 0.0625 of itself, at 600 ms there is none; on its way out it
/// shows no pointer and takes no press, which reaches the window.
#[test]
fn the_list_fades_out_in_600_ms_quart() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let all = options(3);
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    assert!(press(&mut window, at.center()));
    let start = Instant::now();
    let ms = |ms| start + Duration::from_millis(ms);
    let _ = frame(&mut window, ms(0));
    let whole = frame(&mut window, ms(1000));
    let (panel, _) = list(&mut window).ok_or("the list is closed")?;
    let inside = panel.shrink(5.0);
    assert!(named(&mut window, key::Named::Escape));
    let closed = frame(&mut window, ms(2000));
    assert_eq!(ink_in(&closed, inside), ink_in(&whole, inside), "closed");

    let _ = frame(&mut window, ms(2100));
    let cursor = mouse::Cursor::Available(panel.center());
    let viewport = Rectangle::with_size(SIZE);
    let interaction = window
        .element
        .as_widget_mut()
        .overlay(
            &mut window.tree,
            Layout::new(&window.node),
            &window.renderer,
            &viewport,
            Vector::ZERO,
        )
        .map(|mut overlay| {
            let node = overlay.as_overlay_mut().layout(&window.renderer, SIZE);
            overlay
                .as_overlay()
                .mouse_interaction(Layout::new(&node), cursor, &window.renderer)
        });
    assert_eq!(interaction, Some(mouse::Interaction::None));
    assert!(
        !press(&mut window, panel.center()),
        "a leaving row took a press"
    );
    assert!(picked.borrow().is_empty());

    let late = frame(&mut window, ms(2300));
    let share = ink_in(&late, inside) / ink_in(&whole, inside);
    assert!((share - 0.0625).abs() < 0.01, "{share}");
    let _ = frame(&mut window, ms(2600));
    assert!(list(&mut window).is_none(), "still there at 600 ms");
    Ok(())
}

/// The field of the `n`th of the drop-downs in a column.
fn field_of(window: &Window<'_>, n: usize) -> Option<Rectangle> {
    let column = Layout::new(&window.node).children().next()?;
    column.children().nth(n).map(|field| field.bounds())
}

/// Two drop-downs whose lists overlap: the one opened last lies over the
/// other's on its way out, its panel and its texts, whichever stands first.
#[test]
fn a_leaving_list_lies_under_a_new_one() -> TestResult {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
    let all = options(6);
    let picked = Picked::default();
    for (first, then) in [(1, 0), (0, 1)] {
        let mut column = iced_widget::Column::new().spacing(10.0);
        for _ in 0..2 {
            column = column.push(drop_down(&r, &all, None, &picked)?);
        }
        let mut window = Window::new(framed(column, None), SIZE)?;
        let start = Instant::now();
        let ms = |ms| start + Duration::from_millis(ms);
        let at = field_of(&window, first).ok_or("no field")?;
        assert!(press(&mut window, at.center()));
        let _ = frame(&mut window, ms(0));
        let _ = frame(&mut window, ms(1000));
        if first == 0 {
            // The upper list covers the lower field, which a press reaches
            // once Escape has closed the list.
            assert!(named(&mut window, key::Named::Escape));
        }
        let at = field_of(&window, then).ok_or("no field")?;
        assert!(press(&mut window, at.center()), "{then} after {first}");
        let _ = frame(&mut window, ms(2000));
        let both = frame(&mut window, ms(2150));
        let alone = frame(&mut window, ms(4000));
        // Where the new list stands, inside its line.
        let (mut rows, mut other) = (0, 0);
        for y in 0..60_u8 {
            for x in 2..60_u8 {
                let x = at.x + f32::from(x);
                let y = at.y + at.height + 2.0 + f32::from(y);
                assert_eq!(
                    px(&both, x, y),
                    px(&alone, x, y),
                    "{then} over {first}: {x}, {y}"
                );
                rows += 1;
                other += usize::from(px(&alone, x, y) != Some(WHITE));
            }
        }
        assert_eq!(rows, other, "the new list is open over it all");
        // The other's was still there, beside or below the new one.
        assert!(both != alone, "no list was leaving");
    }
    Ok(())
}

/// With fades of 0 ms and under less motion the list is whole in its first
/// frame and gone with the one that closes it.
#[test]
fn fades_of_zero_show_the_list_at_once() -> TestResult {
    let preset = native_theme::Theme::preset(Preset::KdeBreeze);
    let mut themes: Vec<ResolvedTheme> = [
        native_theme::MotionPreference::None,
        native_theme::MotionPreference::Reduced,
    ]
    .into_iter()
    .map(|motion| preset.resolve(&ThemeContext::dark().with_motion(motion)))
    .collect();
    let kde = preset.resolve(&ThemeContext::dark());
    let mut none = kde.combo_box.list_exit_transition.ok_or("no exit")?;
    none.duration_ms = 0;
    let list_patch = ComboBoxRule::new().list(PartPatch::new().transition(Some(none)));
    let mut still = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().combo_box(list_patch))
        .resolve(&ThemeContext::dark());
    still.combo_box.list_exit_transition = Some(none);
    themes.push(still);
    let all = options(3);
    for (i, r) in themes.iter().enumerate() {
        let picked = Picked::default();
        let mut window = Window::new(framed(drop_down(r, &all, None, &picked)?, None), SIZE)?;
        let at = field(&window).ok_or("no field")?;
        assert!(press(&mut window, at.center()));
        let start = Instant::now();
        let first = frame(&mut window, start);
        let settled = frame(&mut window, start + Duration::from_secs(1));
        assert!(first == settled, "theme {i}: not whole at once");
        assert!(named(&mut window, key::Named::Escape));
        assert!(list(&mut window).is_none(), "theme {i}: still there");
    }
    Ok(())
}

/// A drop-down disabled while its list is open takes no row any more: the
/// list leaves as by Escape, at once where no exit is stated, and the
/// window is told.
#[test]
fn a_list_disabled_while_open_takes_no_event() -> TestResult {
    for exit in [true, false] {
        let mut r = kde();
        if !exit {
            r.combo_box.list_exit_transition = None;
        }
        let all = options(3);
        let picked = Picked::default();
        let ours = |enabled| {
            let ours = drop_down(&r, &all, None, &picked)?.on_open(()).on_close(());
            Mapped::Ok(framed(ours.enabled(enabled), None))
        };
        let mut window = Window::new(ours(true)?, SIZE)?;
        let at = field(&window).ok_or("no field")?;
        assert!(press(&mut window, at.center()));
        let start = Instant::now();
        let _ = frame(&mut window, start);
        let _ = frame(&mut window, start + Duration::from_secs(1));
        let (panel, _) = list(&mut window).ok_or("no list")?;
        window.rebuild(ours(false)?);
        assert_eq!(list(&mut window).is_some(), exit);
        let first_row = Point::new(panel.center_x(), panel.y + 15.0);
        let moved = Event::Mouse(mouse::Event::CursorMoved {
            position: first_row,
        });
        let (_, told) = send_told(&mut window, moved, mouse::Cursor::Available(first_row));
        assert_eq!(told, 1, "on_close");
        let _ = press(&mut window, first_row);
        let _ = named(&mut window, key::Named::Enter);
        assert!(picked.borrow().is_empty(), "exit: {exit}");
        let _ = frame(&mut window, start + Duration::from_secs(2));
        let _ = frame(&mut window, start + Duration::from_secs(4));
        assert!(list(&mut window).is_none());
    }
    Ok(())
}

/// A list on its way out that opens again takes the keys again.
#[test]
fn a_leaving_list_opens_again() -> TestResult {
    let r = kde();
    let all = options(3);
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    assert!(press(&mut window, at.center()));
    let start = Instant::now();
    let ms = |ms| start + Duration::from_millis(ms);
    let _ = frame(&mut window, ms(0));
    let _ = frame(&mut window, ms(1000));
    assert!(press(&mut window, at.center()), "closed by a press");
    let _ = frame(&mut window, ms(1100));
    assert!(list(&mut window).is_some(), "gone at once");
    assert!(press(&mut window, at.center()), "opened by a press");
    let _ = frame(&mut window, ms(1110));
    assert!(named(&mut window, key::Named::ArrowDown));
    let _ = named(&mut window, key::Named::Enter);
    assert_eq!(*picked.borrow(), ["Option 1"]);
    Ok(())
}

/// The keys K185 presses on a closed combo box, each with its name: the
/// arrows, paging, Home, End, the letter D, Space, Alt+Down, Alt+Up, F4
/// and Enter (iced's Enter is Return too).
pub(crate) fn k185_keys() -> Vec<(&'static str, Event)> {
    let plain = |named| key_event(keyboard::Key::Named(named), None, false);
    let alt = |named| {
        held_key(
            keyboard::Key::Named(named),
            None,
            false,
            keyboard::Modifiers::ALT,
        )
    };
    vec![
        ("Down", plain(key::Named::ArrowDown)),
        ("Page Down", plain(key::Named::PageDown)),
        ("Up", plain(key::Named::ArrowUp)),
        ("Alt+Up", alt(key::Named::ArrowUp)),
        ("Page Up", plain(key::Named::PageUp)),
        ("Home", plain(key::Named::Home)),
        ("End", plain(key::Named::End)),
        (
            "D",
            key_event(keyboard::Key::Character("d".into()), Some("d"), false),
        ),
        (
            "Space",
            key_event(keyboard::Key::Named(key::Named::Space), Some(" "), false),
        ),
        ("Alt+Down", alt(key::Named::ArrowDown)),
        ("F4", plain(key::Named::F4)),
        ("Enter", plain(key::Named::Enter)),
    ]
}

pub(crate) fn named(window: &mut Window<'_>, named: key::Named) -> bool {
    send(
        window,
        key_event(keyboard::Key::Named(named), None, false),
        mouse::Cursor::Unavailable,
    )
}

fn repeated(window: &mut Window<'_>, named: key::Named) -> bool {
    send(
        window,
        key_event(keyboard::Key::Named(named), None, true),
        mouse::Cursor::Unavailable,
    )
}

pub(crate) fn letter(window: &mut Window<'_>, letter: &str) -> bool {
    send(
        window,
        key_event(keyboard::Key::Character(letter.into()), Some(letter), false),
        mouse::Cursor::Unavailable,
    )
}

/// Whether `pixel` is `color` within `steps` a channel.
pub(crate) fn near(pixel: Option<[u8; 3]>, color: Color, steps: f32) -> bool {
    let want = [color.r, color.g, color.b].map(|c| (c * 255.0).round());
    pixel.is_some_and(|got| {
        got.iter()
            .zip(want)
            .all(|(&got, want)| (f32::from(got) - want).abs() <= steps)
    })
}

/// `color` laid over the opaque `under`.
pub(crate) fn over(under: Color, color: Color) -> Color {
    let a = color.a;
    Color {
        r: color.r * a + under.r * (1.0 - a),
        g: color.g * a + under.g * (1.0 - a),
        b: color.b * a + under.b * (1.0 - a),
        a: 1.0,
    }
}

const WHITE: [u8; 3] = [255, 255, 255];

/// The drop-down's state: the window's root, as iced's container keeps its
/// content's state in its own tree.
fn state<'t>(
    window: &'t Window<'_>,
) -> Option<&'t State<<iced::Renderer as text::Renderer>::Paragraph>> {
    state_of(&window.tree)
}

/// The window drawn with its open list over it, at scale 1 over white, what
/// comes or goes settled.
pub(crate) fn shot(window: &mut Window<'_>) -> Vec<u8> {
    shot_at(window, mouse::Cursor::Unavailable)
}

/// [`shot`], the list under `cursor`.
fn shot_at(window: &mut Window<'_>, cursor: mouse::Cursor) -> Vec<u8> {
    let now = Instant::now();
    for at in [now, now + Duration::from_secs(1)] {
        if window.redraw_at(at).layout_invalid {
            window.relayout();
        }
    }
    drawn(window, cursor)
}

/// The window drawn as its last frame left it, its overlay under `cursor`,
/// at scale 1 over white.
pub(crate) fn drawn(window: &mut Window<'_>, cursor: mouse::Cursor) -> Vec<u8> {
    drawn_at(window, cursor, 1.0)
}

/// [`drawn`] at `scale`.
pub(crate) fn drawn_at(window: &mut Window<'_>, cursor: mouse::Cursor, scale: f32) -> Vec<u8> {
    let viewport = Rectangle::with_size(window.size);
    window.renderer.reset(viewport);
    let style = renderer::Style {
        text_color: Color::BLACK,
    };
    window.element.as_widget().draw(
        &window.tree,
        &mut window.renderer,
        &Theme::Light,
        &style,
        Layout::new(&window.node),
        mouse::Cursor::Unavailable,
        &viewport,
    );
    if let Some(mut overlay) = window.element.as_widget_mut().overlay(
        &mut window.tree,
        Layout::new(&window.node),
        &window.renderer,
        &viewport,
        Vector::ZERO,
    ) {
        let node = overlay
            .as_overlay_mut()
            .layout(&window.renderer, window.size);
        window.renderer.with_layer(viewport, |renderer| {
            overlay
                .as_overlay()
                .draw(renderer, &Theme::Light, &style, Layout::new(&node), cursor);
        });
    }
    let physical = Size::new(
        (window.size.width * scale).round() as u32,
        (window.size.height * scale).round() as u32,
    );
    window.renderer.screenshot(physical, scale, Color::WHITE)
}

/// kde-breeze's list: 30 px rows (an 18 px line box, Qt's whole pixels,
/// and 6 above and below, K132), the panel's padding −1 and its 1 px line
/// (K131) putting the first row's top at the panel's outer top and the
/// rows from its outer left to its outer right; ten rows shown of twelve
/// (`combo_box.max_rows`), the first 1 higher (K982), the panel 301 px
/// tall, right below the field
/// and 1 px past it at each side (the list's margin −1 at the sides, 0 on
/// top: Qt's popup is the widget's width, its frame 1 in, measured
/// 2026-12-15); the rest scrolls.
#[test]
fn rows_are_30_and_reach_the_outer_edge() -> TestResult {
    let r = kde();
    let all = options(12);
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
    let at = drawn_field(&window, &r).ok_or("no field")?;
    assert_eq!(at.height, 30.0, "the field's height (U80)");
    assert_eq!(
        field(&window).map(|widget| widget.height),
        Some(32.0),
        "the widget's (K254)"
    );
    assert!(list(&mut window).is_none(), "open before a press");
    let _ = press(&mut window, at.center());
    let (panel, area) = list(&mut window).ok_or("no list after a press")?;
    assert_eq!(area, panel, "the rows from the panel's outer edge");
    let look = drop_down_look(&r)?;
    let size = look.list.text_size.ok_or("no row text size")?;
    assert_eq!(look.row_height(size), 30.0);
    assert_eq!(
        panel,
        Rectangle::new(
            Point::new(at.x - 1.0, at.y + at.height),
            Size::new(at.width + 2.0, 301.0)
        )
    );
    Ok(())
}

/// Over all presets without a list of their own for a combo box, a row of
/// the open list is as high as the menu's row it is drawn as
/// (`menu.item(NONE)`), also where that is stated 60 high at least.
#[test]
fn a_menus_row_in_the_list_is_as_high_as_the_menus() -> TestResult {
    let mut taller = 0;
    let high = PartPatch::new().min_size([None, Some(60.0)]);
    let high = ThemePatch::new().menu(native_theme::MenuRule::new().item(high));
    for (preset, patch) in Preset::ALL
        .iter()
        .flat_map(|preset| [(preset, ThemePatch::new()), (preset, high.clone())])
    {
        let r = native_theme::Theme::preset(*preset)
            .with_patch(patch)
            .resolve(&ThemeContext::light());
        let look = drop_down_look(&r)?;
        if !r.combo_box.list(WidgetState::NONE).stated.is_empty() {
            continue;
        }
        let size = look.list.text_size.ok_or("no row text size")?;
        let item = r.menu.item(WidgetState::NONE);
        let pad = &look.list.row_padding;
        let content = look.row_line(size) + pad.top + pad.bottom;
        let want = match (item.max_size[1], item.min_size[1]) {
            (Some(height), _) => height,
            (None, Some(least)) => content.max(least),
            (None, None) => content,
        };
        assert_eq!(look.row_height(size), want, "{preset:?}");
        taller += usize::from(want > content);
        let all = options(3);
        let picked = Picked::default();
        let mut window = Window::new(
            framed(drop_down(&r, &all, None, &picked)?, None),
            Size::new(400.0, 600.0),
        )?;
        let at = drawn_field(&window, &r).ok_or("no field")?;
        let _ = press(&mut window, at.center());
        let (panel, _) = list(&mut window).ok_or("no list after a press")?;
        let tall = 3.0 * want + look.list.inset().y();
        assert!(
            (panel.height - tall).abs() < 0.01,
            "{preset:?}: {panel:?}, rows of {want}"
        );
    }
    assert!(taller > 0, "a preset states a row taller than its line");
    Ok(())
}

/// kde-breeze's colour swatch (K133, measured on a `KColorCombo`): a
/// field whose label room is (7, 7, 121, 18) draws the box (7, 7, 122,
/// 18), the room and 1 px of the arrow's column; a row (0, 0, 129, 24)
/// draws (3, 3, 123, 18); corners 2.
#[test]
fn the_swatch_takes_k133s_rectangles() -> TestResult {
    let look = drop_down_look(&kde())?;
    let swatch = look.swatch.ok_or("kde-breeze states no swatch")?.swatch;
    assert_eq!(swatch.radius, 2.0);
    assert_eq!(
        swatch_box(
            Rectangle::new(Point::new(7.0, 7.0), Size::new(121.0, 18.0)),
            swatch.field_inset
        ),
        Rectangle::new(Point::new(7.0, 7.0), Size::new(122.0, 18.0))
    );
    assert_eq!(
        swatch_box(
            Rectangle::new(Point::ORIGIN, Size::new(129.0, 24.0)),
            Edges::all(swatch.row_inset)
        ),
        Rectangle::new(Point::new(3.0, 3.0), Size::new(123.0, 18.0))
    );
    Ok(())
}

/// A colour combo box on kde-breeze: the field shows the chosen colour's
/// box in the label's room and 1 px of the arrow's column, and no text;
/// its open list's rows are the row text's line and twice the row inset
/// high (24, K133), each its colour's box 3 in from the row's edge.
#[test]
fn a_colour_combo_box_shows_its_colours() -> TestResult {
    let r = kde();
    let all: Vec<String> = ["red", "green"].map(str::to_owned).to_vec();
    let colour = |name: &String| match name.as_str() {
        "red" => Some(Color::from_rgb8(255, 0, 0)),
        "green" => Some(Color::from_rgb8(0, 160, 0)),
        _ => None,
    };
    let picked = Picked::default();
    let ours = drop_down(&r, &all, all.first(), &picked)?.swatches(colour);
    let mut window = Window::new(framed(ours, None), SIZE)?;
    let at = drawn_field(&window, &r).ok_or("no field")?;
    let look = drop_down_look(&r)?;
    let size = look.text_size.ok_or("no text size")?;
    let pad = look.padding;
    let room = Rectangle {
        x: at.x + pad.left,
        y: at.y + pad.top,
        width: at.width - pad.left - pad.right - look.column(size),
        height: at.height - pad.top - pad.bottom,
    };
    let pixels = shot(&mut window);
    let red = Color::from_rgb8(255, 0, 0);
    for (x, y) in [
        (room.x + 3.0, room.center_y()),
        (room.center_x(), room.y + 0.5),
    ] {
        assert!(near(px(&pixels, x, y), red, 1.0), "({x}, {y}) in the box");
    }
    let (x, y) = (room.x + room.width + 0.5, room.center_y());
    assert!(near(px(&pixels, x, y), red, 1.0), "({x}, {y}) in the box");
    assert!(
        !near(px(&pixels, x + 1.0, y), red, 60.0),
        "the box reaches 1 px into the arrow's column, no further"
    );
    let _ = press(&mut window, at.center());
    let (_, area) = list(&mut window).ok_or("no list after a press")?;
    let line = look.row_line(look.list.text_size.ok_or("no row text size")?);
    let row = line + 2.0 * 3.0;
    assert_eq!(row, 24.0, "a colour's row (K133)");
    assert_eq!(area.height, 2.0 * row, "two rows");
    let pixels = shot(&mut window);
    let green = Color::from_rgb8(0, 160, 0);
    let second = area.y + row;
    assert!(near(px(&pixels, area.x + 4.0, second + 4.0), green, 1.0));
    assert!(!near(px(&pixels, area.x + 1.5, second + 12.0), green, 60.0));
    Ok(())
}

/// A colour list's options, "Custom" first: `custom`'s colour, then 26
/// listed ones.
fn colour_options() -> Vec<String> {
    std::iter::once("Custom".to_owned())
        .chain((1..27).map(|n| format!("#{n}")))
        .collect()
}

/// A colour combo box of [`colour_options`] with the second row selected,
/// the custom row showing `custom`, opened by a press.
fn open_colours<'a>(
    r: &'a ResolvedTheme,
    all: &'a [String],
    picked: &'a Picked,
    custom: Option<Color>,
) -> Result<Window<'a>, Box<dyn std::error::Error>> {
    let ours = drop_down(r, all, all.get(1), picked)?
        .swatches(move |name| match name.as_str() {
            "Custom" => custom,
            _ => Some(Color::from_rgb8(0, 160, 0)),
        })
        .swatch_texts(|name| name == "Custom")
        .width(Length::Fixed(200.0));
    let mut window = Window::new(framed(ours, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let _ = press(&mut window, at.center());
    Ok(window)
}

/// The look of the pixel 2 px below the top of row `row`'s highlight in the
/// open list `area`, between the line and the colour's box.
fn ring(pixels: &[u8], area: Rectangle, row: f32) -> Option<[u8; 3]> {
    px(pixels, area.center_x(), area.y + 24.0 * row + 2.0)
}

/// A colour combo box's rows are a list's (K213): no highlight at rest, the
/// current row, the row the pointer is on after a key moved the current one
/// away, and both, a held button adding nothing, each drawn 1 and 2 inside
/// the row under the colour's box.
#[test]
fn colour_rows_take_the_list_s_four_looks() -> TestResult {
    for (context, hovered) in [
        (ThemeContext::light(), [0xbc, 0xdf, 0xf1]),
        (ThemeContext::dark(), [0x26, 0x4a, 0x5e]),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let all = colour_options();
        let picked = Picked::default();
        let mut window = open_colours(&r, &all, &picked, None)?;
        let (_, area) = list(&mut window).ok_or("no list")?;
        let selected = Color::from_rgb8(0x3d, 0xae, 0xe9);
        let both = Color::from_rgb8(0x44, 0xbf, 0xff);
        let [red, green, blue] = hovered;
        let hovered = Color::from_rgb8(red, green, blue);

        let pixels = shot(&mut window);
        let rest = ring(&pixels, area, 3.0);
        assert!(near(ring(&pixels, area, 1.0), selected, 1.0), "current");
        for x in [area.x + 1.0, area.x + area.width - 2.0] {
            let edge = px(&pixels, x, area.y + 24.0 + 12.0);
            assert_eq!(edge, rest, "the highlight is 2 inside at the sides");
        }
        assert!(
            near(
                px(&pixels, area.x + 2.0, area.y + 24.0 + 12.0),
                selected,
                1.0
            ),
            "its line 2 in from the row's left"
        );

        let third = Point::new(area.center_x(), area.y + 24.0 * 3.0 + 12.0);
        let cursor = mouse::Cursor::Available(third);
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: third });
        let _ = send(&mut window, moved, cursor);
        let pixels = shot_at(&mut window, cursor);
        assert!(
            near(ring(&pixels, area, 3.0), both, 1.0),
            "current and pointed"
        );
        assert_eq!(
            ring(&pixels, area, 1.0),
            rest,
            "the first is no longer current"
        );

        let down = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let _ = send(&mut window, down, cursor);
        let pixels = shot_at(&mut window, cursor);
        assert!(near(ring(&pixels, area, 3.0), both, 1.0), "held");

        let mut window = open_colours(&r, &all, &picked, None)?;
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: third });
        let _ = send(&mut window, moved, cursor);
        assert!(named(&mut window, key::Named::ArrowDown));
        let pixels = shot_at(&mut window, cursor);
        assert!(
            near(ring(&pixels, area, 4.0), selected, 1.0),
            "current by key"
        );
        assert!(
            near(ring(&pixels, area, 3.0), hovered, 1.0),
            "pointed alone: {:?}",
            ring(&pixels, area, 3.0)
        );
    }
    Ok(())
}

/// A colour combo box's list shows 13 rows of 24 before it scrolls (K213),
/// where a text's shows 10.
#[test]
fn a_colour_list_shows_thirteen_rows() -> TestResult {
    let r = kde();
    let all = colour_options();
    assert_eq!(all.len(), 27);
    let picked = Picked::default();
    let mut window = open_colours(&r, &all, &picked, None)?;
    let (_, area) = list(&mut window).ok_or("no list")?;
    assert_eq!(area.height, 312.0);
    Ok(())
}

/// The custom row's text stands 4 in from the row's left and top in both
/// reading directions (K214), in the list's label colour while it has no
/// colour, over its box in black above the value 128 and in white at it.
#[test]
fn the_custom_row_s_text_is_the_list_s_or_over_its_box() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let context = ThemeContext::light().with_direction(direction);
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let all = colour_options();
        let picked = Picked::default();
        let text = text_color_of(&r.list.item_label(WidgetState::NONE)).ok_or("no label")?;
        let (white, black) = (Color::WHITE, Color::BLACK);
        for (custom, ink) in [
            (None, text),
            (Some(Color::from_rgb8(128, 10, 10)), white),
            (Some(Color::from_rgb8(129, 10, 10)), black),
        ] {
            let mut window = open_colours(&r, &all, &picked, custom)?;
            let (_, area) = list(&mut window).ok_or("no list")?;
            let pixels = shot(&mut window);
            let under = px(&pixels, area.x + 160.0, area.y + 12.0);
            if let Some(colour) = custom {
                assert!(near(under, colour, 1.0), "the box");
            }
            let [red, green, blue] = under.ok_or("no row")?;
            let ground = Color::from_rgb8(red, green, blue);
            // The box, its corners apart, left of the scroll bar.
            let inked: Vec<(u32, u32)> = (4..20)
                .flat_map(|y| (4..170).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    let got = px(&pixels, area.x + x as f32, area.y + y as f32);
                    !near(got, ground, 2.0)
                })
                .collect();
            let left = inked.iter().map(|&(x, _)| x).min().ok_or("no ink")?;
            let right = inked.iter().map(|&(x, _)| x).max().ok_or("no ink")?;
            assert!((4..8).contains(&left), "{direction:?}: ink from {left}");
            assert!(
                (right as f32) < area.width / 2.0,
                "{direction:?} {custom:?}: ink to {right} of {}",
                area.width
            );
            assert!(
                inked.iter().any(|&(x, y)| near(
                    px(&pixels, area.x + x as f32, area.y + y as f32),
                    ink,
                    40.0
                )),
                "{direction:?} {custom:?}: no ink of {ink:?}"
            );
        }
    }
    Ok(())
}

/// The field shows a colour that is in no row while no option is selected.
#[test]
fn the_field_shows_a_colour_of_no_row() -> TestResult {
    let r = kde();
    let all = colour_options();
    let picked = Picked::default();
    let blue = Color::from_rgb8(0, 0, 200);
    let ours = drop_down(&r, &all, None, &picked)?
        .swatches(|_| Some(Color::BLACK))
        .swatch_shown(Some(blue));
    let mut window = Window::new(framed(ours, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let pixels = shot(&mut window);
    assert!(near(px(&pixels, at.x + 20.0, at.center_y()), blue, 1.0));
    Ok(())
}

/// Where the theme states no swatch, the field's colour box ends the
/// field's own padding before the arrow's column, in both reading
/// directions.
#[test]
fn a_colour_box_without_a_swatch_keeps_off_the_arrow() -> TestResult {
    let blue = Color::from_rgb8(0, 0, 200);
    for preset in [Preset::Adwaita, Preset::Material3] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let context = ThemeContext::light().with_direction(direction);
            let r = native_theme::Theme::preset(preset).resolve(&context);
            let look = drop_down_look(&r)?;
            assert!(look.swatch.is_none(), "{preset:?} states no swatch");
            let all = colour_options();
            let picked = Picked::default();
            let ours = drop_down(&r, &all, None, &picked)?
                .swatches(|_| Some(Color::BLACK))
                .swatch_shown(Some(blue))
                .width(Length::Fixed(220.0));
            let mut window = Window::new(framed(ours, None), SIZE)?;
            let at = field(&window).ok_or("no field")?;
            let size = look.text_size.ok_or("no label size")?;
            let column = look.column_in(at, size);
            let pad = look.padding;
            let (from, to) = if direction == Direction::Rtl {
                (
                    column.x + column.width + pad.left,
                    at.x + at.width - pad.right,
                )
            } else {
                (at.x + pad.left, column.x - pad.right)
            };
            assert!(pad.left > 0.0 && pad.right > 0.0, "{preset:?} pads");
            let pixels = shot(&mut window);
            let filled: Vec<u32> = (0..SIZE.width as u32)
                .filter(|&x| near(px(&pixels, x as f32, at.center_y()), blue, 1.0))
                .collect();
            let first = filled.first().ok_or("no box")?;
            let last = filled.last().ok_or("no box")?;
            assert!(
                (*first as f32 - from).abs() <= 1.0 && (*last as f32 + 1.0 - to).abs() <= 1.0,
                "{preset:?} {direction:?}: the box from {first} to {last}, not {from} to {to}"
            );
        }
    }
    Ok(())
}

/// Where the theme states no swatch, a colour combo box's rows are another
/// drop-down's, as many and as high.
#[test]
fn colour_rows_of_a_theme_without_a_swatch_are_its_own() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let all = colour_options();
    let picked = Picked::default();
    let mut coloured = open_colours(&r, &all, &picked, None)?;
    let mut plain = Window::new(
        framed(
            drop_down(&r, &all, all.get(1), &picked)?.width(Length::Fixed(200.0)),
            None,
        ),
        SIZE,
    )?;
    let at = field(&plain).ok_or("no field")?;
    let _ = press(&mut plain, at.center());
    assert_eq!(list(&mut coloured), list(&mut plain));
    let (_, area) = list(&mut plain).ok_or("no list")?;
    let (ours, theirs) = (shot(&mut coloured), shot(&mut plain));
    // The custom row, a text in both.
    for x in 0..area.width as u32 {
        let at = (area.x + x as f32, area.y + 12.0);
        assert_eq!(px(&ours, at.0, at.1), px(&theirs, at.0, at.1), "{x}");
    }
    Ok(())
}

/// A stated line is laid as stated, never multiplied (S §3.1, the text
/// line): kde-breeze with `combo_box.label`'s line patched to 40 and
/// `combo_box.item_label`'s to 26, lines no size by the multiplier gives:
/// the field is the label's line and its padding tall, and each row of the
/// open list the rows' line and the row padding.
#[test]
fn a_stated_line_is_laid_as_stated() -> TestResult {
    let patch = ThemePatch::new().combo_box(
        ComboBoxRule::new()
            .label(native_theme::TextPatch::new().line_height(40.0))
            .item_label(native_theme::TextPatch::new().line_height(26.0)),
    );
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let look = drop_down_look(&r)?;
    let size = look.text_size.ok_or("no label size")?;
    let row_size = look.list.text_size.ok_or("no row text size")?;
    let multiplier = r.typography.line_height_multiplier;
    assert!((size * multiplier - 40.0).abs() > 1.0 && (row_size * multiplier - 26.0).abs() > 1.0);
    let pad = look.padding;
    let row_pad = look.list.row_padding;
    assert_eq!(look.line_box(size), 40.0);
    assert_eq!(
        look.row_height(row_size),
        26.0 + row_pad.top + row_pad.bottom
    );

    let all = options(3);
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
    let at = drawn_field(&window, &r).ok_or("no field")?;
    assert_eq!(at.height, 40.0 + pad.top + pad.bottom, "the field's height");
    let _ = press(&mut window, at.center());
    let (panel, _) = list(&mut window).ok_or("no list after a press")?;
    let list_pad = look.list.padding;
    let first = look.list.first_row_padding;
    assert_eq!(
        panel.height,
        (26.0 + first.top + first.bottom)
            + 2.0 * (26.0 + row_pad.top + row_pad.bottom)
            + list_pad.top
            + list_pad.bottom,
        "three rows of the stated line, the first with its own padding (K982)"
    );
    Ok(())
}

/// K982: kde-breeze's open list's first row has `combo_box.first_row_padding`
/// round its text, 1 more below it than a row's: 31 high, the rows below it
/// 30 and 1 lower. A press on the first row's last pixel row takes the first
/// option, one on the next pixel row the second, and one on the second
/// row's next the third.
#[test]
fn the_first_row_is_one_higher_as_k982_reads() -> TestResult {
    let r = kde();
    let look = drop_down_look(&r)?;
    let first = r
        .combo_box
        .first_row_padding
        .ok_or("kde-breeze states a first row")?;
    let row = look.row_height(look.list.text_size.ok_or("no row text size")?);
    let pad = look.list.row_padding;
    let extra = first.top + first.bottom - pad.top - pad.bottom;
    assert_eq!((row, extra), (30.0, 1.0), "K982's rows");
    let all = options(5);
    let list_pad = look.list.padding;
    for (y, want) in [
        (row + extra - 0.5, "Option 1"),
        (row + extra + 0.5, "Option 2"),
        (2.0 * row + extra + 0.5, "Option 3"),
    ] {
        let picked = Picked::default();
        let mut window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
        let at = field(&window).ok_or("no field")?;
        let _ = press(&mut window, at.center());
        let start = Instant::now();
        let _ = frame(&mut window, start);
        let _ = frame(&mut window, start + Duration::from_secs(1));
        let (panel, area) = list(&mut window).ok_or("no list")?;
        assert_eq!(
            panel.height,
            5.0 * row + extra + list_pad.top + list_pad.bottom,
            "the panel"
        );
        let _ = press(&mut window, Point::new(area.center_x(), area.y + y));
        assert_eq!(*picked.borrow(), [want], "at {y}");
    }
    Ok(())
}

/// [`row_text_padding`]: in a list of text the first row's text stands in
/// `combo_box.first_row_padding` (K982), every other row's in the list's
/// row padding; in a colour combo box's list every row's, the first's too,
/// in the swatch's own room.
#[test]
fn a_row_s_text_padding_is_the_first_row_s_or_the_list_s() -> TestResult {
    let r = kde();
    let look = drop_down_look(&r)?;
    let list = &look.list;
    assert_ne!(
        list.first_row_padding, list.row_padding,
        "kde-breeze's first row has a padding of its own"
    );
    assert_eq!(row_text_padding(list, None, 0), list.first_row_padding);
    for index in [1, 2, 7] {
        assert_eq!(
            row_text_padding(list, None, index),
            list.row_padding,
            "row {index}"
        );
    }
    let swatch = look.swatch.as_ref().ok_or("kde-breeze states a swatch")?;
    for index in [0, 1, 7] {
        assert_eq!(
            row_text_padding(list, Some(swatch), index),
            swatch.text_padding(),
            "a colour row {index}"
        );
    }
    Ok(())
}

/// kde-breeze with the list's padding patched to `padding`.
fn list_padded(padding: f32) -> ResolvedTheme {
    let patch = ThemePatch::new()
        .combo_box(ComboBoxRule::new().list(PartPatch::new().padding(Edges::all(padding))));
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light())
}

/// The window's pixels with the list open on `selected` of twelve options,
/// and the open panel.
fn open_on(
    r: &ResolvedTheme,
    all: &[String],
    selected: Option<usize>,
) -> Result<(Vec<u8>, Rectangle), Box<dyn std::error::Error>> {
    let picked = Picked::default();
    let chosen = selected.and_then(|i| all.get(i));
    let mut window = Window::new(framed(drop_down(r, all, chosen, &picked)?, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let _ = press(&mut window, at.center());
    let (panel, _) = list(&mut window).ok_or("no list")?;
    let pixels = shot(&mut window);
    Ok((pixels, panel))
}

/// The pixel at whole `(x, y)` of a 400 × 400 shot.
pub(crate) fn px(shot: &[u8], x: f32, y: f32) -> Option<[u8; 3]> {
    let i = (y as usize * SIZE.width as usize + x as usize) * 4;
    let rgb = shot.get(i..i + 3)?;
    Some([rgb[0], rgb[1], rgb[2]])
}

/// The open list of a kde-breeze drop-down is filled as Breeze fills a
/// combo box's popup, the menu's panel (K131: #f4f5f5 light, #1c1f22 dark,
/// measured on the painted panel; the #eff0f1 / #202326 read before was
/// the list's transparent inside; backlog 5674): a row at rest, none
/// current, shows the panel's fill.
#[test]
fn a_kde_list_is_filled_as_breezes_popup() -> TestResult {
    let all = options(3);
    for (context, want) in [
        (ThemeContext::light(), [0xf4, 0xf5, 0xf5]),
        (ThemeContext::dark(), [0x1c, 0x1f, 0x22]),
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let (pixels, panel) = open_on(&r, &all, None)?;
        let at = px(
            &pixels,
            panel.x + panel.width - 6.0,
            panel.y + panel.height - 8.0,
        );
        assert_eq!(at, Some(want), "{context:?}");
    }
    Ok(())
}

/// With the list's padding 0 or 2 inside its 1 px line, the first row
/// current and the last row current (scrolled into view) are highlighted
/// inside the line: the line's rows are as with no row current, the first
/// row inside it is not (5661). kde-breeze's −1 puts the rows over the
/// line, its first and last rows of pixels the highlight's (K131).
#[test]
fn first_and_last_row_highlighted_leave_the_frame_whole() -> TestResult {
    let all = options(12);
    for padding in [0.0, 2.0, -1.0] {
        let r = list_padded(padding);
        let (none, panel) = open_on(&r, &all, None)?;
        let x = panel.center_x();
        let top = panel.y;
        let bottom = panel.y + panel.height - 1.0;
        let inside = (1.0 + padding).max(0.0);
        for (row, line, first) in [(0, top, top + inside), (11, bottom, bottom - inside)] {
            let (current, _) = open_on(&r, &all, Some(row))?;
            if padding >= 0.0 {
                assert_eq!(
                    px(&current, x, line),
                    px(&none, x, line),
                    "padding {padding}, row {row}: the line"
                );
            }
            assert_ne!(
                px(&current, x, first),
                px(&none, x, first),
                "padding {padding}, row {row}: the highlight's first row of pixels"
            );
        }
    }
    Ok(())
}

/// With the rows' corners unstated, a row rounds where it meets a corner
/// of the panel's inside, the list scrolled or not: the last row, current
/// and scrolled into view, leaves the inside's bottom left corner pixel
/// nearer the panel than its own foot, which it draws along further in.
/// (Its right end stops at the scroll bar, short of the inside's corner.)
/// The rows draw in the scroll area's own coordinates, the inside in the
/// window's.
#[test]
fn a_scrolled_row_with_unstated_corners_rounds_at_the_frame() -> TestResult {
    let r = list_padded(0.0);
    let all = options(12);
    let picked = Picked::default();
    let mut dropdown = drop_down(&r, &all, all.get(11), &picked)?;
    assert!(dropdown.look.list.inner_radius >= 1.0, "a rounded inside");
    for row in &mut dropdown.look.list.rows {
        row.corners = false;
    }
    let mut window = Window::new(framed(dropdown, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let _ = press(&mut window, at.center());
    let _ = send(
        &mut window,
        Event::Window(window::Event::RedrawRequested(
            iced_core::time::Instant::now(),
        )),
        mouse::Cursor::Unavailable,
    );
    let (panel, area) = list(&mut window).ok_or("no list")?;
    let shot = shot(&mut window);
    let foot = area.y + area.height - 1.0;
    let distance = |a: Option<[u8; 3]>, b: Option<[u8; 3]>| match (a, b) {
        (Some(a), Some(b)) => a
            .iter()
            .zip(b)
            .map(|(x, y)| u32::from(x.abs_diff(y)))
            .sum::<u32>(),
        _ => u32::MAX,
    };
    // The highlight's foot: its line where it states one, else its fill.
    let highlight = px(&shot, area.center_x(), foot);
    let rest = px(&shot, area.center_x(), panel.y + 4.0);
    assert_ne!(highlight, rest, "the last row is current");
    assert_eq!(px(&shot, area.x + 4.0, foot), highlight, "along the foot");
    let corner = px(&shot, area.x, foot);
    assert!(
        distance(corner, rest) < distance(corner, highlight),
        "the corner {corner:?}: the panel's {rest:?}, not the row's {highlight:?}"
    );
    Ok(())
}

/// A label longer than its room is cut at a character and ends in "…",
/// which fits; one more character would not. In the field (the room ends
/// at the arrow's column) and in the list (as wide as the field).
#[test]
fn a_long_label_ends_in_an_ellipsis() -> TestResult {
    let r = kde();
    let long: String = "abcdefghij".repeat(34).chars().take(335).collect();
    let all = vec![long.clone(), "Short".to_owned()];
    let picked = Picked::default();
    let mut window = Window::new(
        framed(drop_down(&r, &all, all.first(), &picked)?, None),
        SIZE,
    )?;
    let look = drop_down_look(&r)?;
    let size = look.text_size.ok_or("no label size")?;
    let line = look.line_box(size);
    let at = field(&window).ok_or("no field")?;
    let pad = look.padding;
    let room = at.width - pad.left - pad.right - look.column(size);
    let width = |content: &str| {
        Paragraph::with_text(line_text(content, size, line, iced::Font::DEFAULT)).min_width()
    };
    let check = |shown: &str, room: f32, what: &str| {
        let kept = shown.strip_suffix('\u{2026}');
        assert!(kept.is_some(), "{what}: {shown:?} does not end in …");
        let kept = kept.unwrap_or_default();
        assert!(long.starts_with(kept), "{what}: {kept:?}");
        assert!(width(shown) <= room, "{what}: {} > {room}", width(shown));
        let more: String = long.chars().take(kept.chars().count() + 1).collect();
        assert!(
            width(&format!("{more}\u{2026}")) > room,
            "{what}: one more fits"
        );
    };
    let shown = state(&window).ok_or("no state")?.label.shown().to_owned();
    check(&shown, room, "the field");
    let _ = press(&mut window, at.center());
    let (_, area) = list(&mut window).ok_or("no list")?;
    let rows = look.list.row_padding;
    let room = area.width - rows.left - rows.right;
    let labels = &state(&window).ok_or("no state")?.list.labels;
    let first = labels.first().ok_or("no row")?.shown().to_owned();
    check(&first, room, "the list");
    assert_eq!(labels.get(1).map(Label::shown), Some("Short"));
    Ok(())
}

/// Near the window's foot, where the list does not fit below the field, it
/// opens above it, its foot at the field's top (K131).
#[test]
fn the_list_opens_upwards_near_the_foot() -> TestResult {
    let r = kde();
    let all = options(12);
    let picked = Picked::default();
    let mut window = Window::new(
        framed(drop_down(&r, &all, None, &picked)?, Some(40.0)),
        SIZE,
    )?;
    let widget = field(&window).ok_or("no field")?;
    assert_eq!(widget.y + widget.height, SIZE.height - 40.0);
    let at = drawn_field(&window, &r).ok_or("no field")?;
    let _ = press(&mut window, at.center());
    let (panel, _) = list(&mut window).ok_or("no list")?;
    assert_eq!(panel.y + panel.height, at.y);
    assert_eq!(panel.height, 301.0, "ten rows, the first 1 higher (K982)");
    Ok(())
}

/// Where neither side holds the list, it takes the side with more room,
/// below on a tie, cut to it; it stays in the window across.
#[test]
fn neither_side_fits_takes_the_larger_cut() {
    let window = Size::new(300.0, 200.0);
    let size = Size::new(100.0, 300.0);
    let low = Rectangle::new(Point::new(10.0, 150.0), Size::new(80.0, 30.0));
    assert_eq!(
        place(low, size, window),
        Rectangle::new(Point::new(10.0, 0.0), Size::new(100.0, 150.0))
    );
    let high = Rectangle::new(Point::new(250.0, 20.0), Size::new(80.0, 30.0));
    assert_eq!(
        place(high, size, window),
        Rectangle::new(Point::new(200.0, 50.0), Size::new(100.0, 150.0))
    );
    let middle = Rectangle::new(Point::new(0.0, 85.0), Size::new(80.0, 30.0));
    assert_eq!(place(middle, size, window).y, 115.0, "below on a tie");
}

/// A row's text is `combo_box.item_label` in the row's state (K132: the
/// view's text, the current row's too); a rule for `HOVER` in another
/// colour gives the current row that colour and leaves the others'.
#[test]
fn row_text_is_the_items_label() -> TestResult {
    let r = kde();
    let look = drop_down_look(&r)?;
    let text = to_color(r.combo_box.item_label(WidgetState::NONE).color);
    for row in &look.list.rows {
        assert_eq!(row.text(), Some(text));
    }
    let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
    let patch = ThemePatch::new().combo_box(
        ComboBoxRule::new()
            .states(WidgetState::HOVER)
            .item_label(native_theme::TextPatch::new().color(red)),
    );
    let patched = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let rows = drop_down_look(&patched)?.list.rows;
    let [rest, current, pressed] = rows.each_ref().map(RowLook::text);
    assert_eq!(rest, Some(text), "the row at rest");
    assert_eq!(current, Some(to_color(red)), "the current row");
    assert_eq!(pressed, Some(to_color(red)), "the current row pressed");
    Ok(())
}

/// Where the theme states the combo box's list, its rows are
/// `combo_box.item(q)` and their text `combo_box.item_label(q)` alone, no
/// list view's highlight, row or label under them (K862), so kde-breeze's
/// rows take no stroke inset and no clip of the list's highlight; and what
/// a theme leaves of them is named, nothing under a preset.
#[test]
fn the_lists_rows_are_the_combo_boxs_items_alone() -> TestResult {
    let r = kde();
    let look = drop_down_look(&r)?.list;
    for (flags, (home, row)) in ROW.into_iter().zip(ROW_HOMES.into_iter().zip(&look.rows)) {
        let own = RowLook::of(
            &r.combo_box.item(flags),
            home,
            Some(&r.combo_box.item_label(flags)),
        )?;
        assert_eq!(row, &own, "{home}");
    }
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(*preset).resolve(&context);
            assert_eq!(drop_down_rows_unmapped(&r), [], "{preset:?}");
        }
    }
    // ios-13 states neither the list nor its items, nor a padding of a list
    // view's rows: its list stated alone.
    let list = ComboBoxRule::new().list(PartPatch::new().padding(Edges::all(2.0)));
    let mut bare = native_theme::Theme::preset(Preset::Ios13)
        .with_patch(ThemePatch::new().combo_box(list))
        .resolve(&ThemeContext::light());
    assert_eq!(
        drop_down_rows_unmapped(&bare),
        [
            "combo_box.item_label(NONE).color",
            "combo_box.item_label(HOVER).color",
            "combo_box.item_label(HOVER|PRESSED).color",
            "combo_box.item(HOVER)",
            "combo_box.item(HOVER|PRESSED)",
            "combo_box.item_label(NONE).size_px",
            "combo_box.row_padding",
        ]
        .map(crate::Unmapped)
    );
    let look = drop_down_look(&bare)?.list;
    assert!(look.rows.iter().all(|row| row.text().is_none()));
    assert_eq!(look.row_padding, iced_widget::button::DEFAULT_PADDING);
    assert_eq!(look.first_row_padding, look.row_padding);
    assert_eq!(look.text_size, None);
    // A padding of a list view's rows stands in for the items' own.
    let rows = native_theme::ListRule::new().row(PartPatch::new().padding(Edges::all(8.0)));
    bare.apply_patch(&ThemePatch::new().list(rows));
    let look = drop_down_look(&bare)?.list;
    assert_eq!(look.row_padding, Padding::new(8.0));
    let named = drop_down_rows_unmapped(&bare);
    assert!(!named.contains(&crate::Unmapped("combo_box.row_padding")));
    Ok(())
}

/// Where the theme states no list of the drop-down, its rows are a menu's,
/// padded on a side `menu.item(NONE)` leaves unstated as the field is, as
/// iced's `PickList` hands its menu its own padding (iced_widget 0.14.2
/// `src/pick_list.rs`, `overlay`): material-3 states a menu's row 16 at its
/// sides and nothing above and below, where its field has 15 inside a line
/// of 1.
#[test]
fn a_menu_row_of_the_list_is_padded_as_the_field_where_unstated() -> TestResult {
    let r = native_theme::Theme::preset(Preset::Material3).resolve(&ThemeContext::light());
    let list = r.combo_box.list(WidgetState::NONE);
    assert!(list.stated.is_empty(), "the preset states the list");
    let item = crate::padding_of(&r.menu.item(WidgetState::NONE));
    assert_eq!(item, [None, Some(16.0), None, Some(16.0)]);
    let rows = drop_down_look(&r)?.list.row_padding;
    assert_eq!([rows.top, rows.bottom], [16.0, 16.0], "the field's");
    assert_eq!([rows.left, rows.right], [16.0, 16.0], "the menu row's");
    Ok(())
}

/// kde-breeze states the combo box's list: the panel is
/// `combo_box.list(NONE)`, as wide as the field, ten rows at most.
/// Where the theme states none (adwaita with material-3's combo box): the
/// menu's panel and items, all rows, as wide as the widest
/// row and no narrower than the field.
#[test]
fn list_stated_and_unstated() -> TestResult {
    let kde = drop_down_look(&kde())?.list;
    assert!(kde.field_wide);
    assert_eq!(kde.max_rows, Some(10));
    let mut silent = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let material = native_theme::Theme::preset(Preset::Material3).resolve(&ThemeContext::light());
    silent.combo_box = material.combo_box;
    let look = drop_down_look(&silent)?;
    let list_look = &look.list;
    assert!(!list_look.field_wide);
    assert_eq!(list_look.max_rows, None);
    let menu_item = silent.menu.item(WidgetState::HOVER);
    let row = RowLook::of(
        &menu_item,
        "menu.item(HOVER)",
        Some(&silent.menu.item_label(WidgetState::HOVER)),
    )?;
    assert_eq!(list_look.rows.get(1), Some(&row));
    let mut all = options(12);
    all.push("A row much wider than the field it opens from".to_owned());
    let picked = Picked::default();
    let mut window = Window::new(
        framed(drop_down(&silent, &all, None, &picked)?.width(120.0), None),
        SIZE,
    )?;
    let at = field(&window).ok_or("no field")?;
    let _ = press(&mut window, at.center());
    let (panel, _) = list(&mut window).ok_or("no list")?;
    let size = match list_look.text_size {
        Some(size) => size,
        None => window.renderer.default_size().0,
    };
    let row = look.row_height(size);
    let rows = row + 12.0 * row + list_look.padding.top + list_look.padding.bottom;
    assert_eq!(panel.height, rows.min(SIZE.height - (at.y + at.height)));
    assert!(panel.width > at.width, "{} <= {}", panel.width, at.width);
    let widest = state(&window).ok_or("no state")?.list.widest;
    let want = widest
        + list_look.row_padding.left
        + list_look.row_padding.right
        + list_look.padding.left
        + list_look.padding.right;
    assert_eq!(panel.width, want);
    Ok(())
}

/// Closed and focused, the keys of K185 act as on Qt's combo box that is
/// not editable, each pressed from the same state (Charlie of Alpha to
/// Echo chosen): Down and Page Down choose Delta, Up, Alt+Up and Page Up
/// Bravo, Home Alpha, End Echo, D Delta, all captured and the list left
/// closed; Space, Alt+Down and F4 open it, captured, choosing nothing;
/// Enter does nothing and passes on.
#[test]
fn closed_keys_choose_open_or_pass_on() -> TestResult {
    let r = kde();
    let all: Vec<String> = ["Alpha", "Bravo", "Charlie", "Delta", "Echo"]
        .map(str::to_owned)
        .to_vec();
    for (name, event) in k185_keys() {
        let picked = Picked::default();
        let mut window = Window::new(
            framed(drop_down(&r, &all, all.get(2), &picked)?, None),
            SIZE,
        )?;
        window.focus(ID);
        let captured = send(&mut window, event, mouse::Cursor::Unavailable);
        let open = state(&window).is_some_and(|s| s.list.open);
        let (chosen, opens, captures) = match name {
            "Down" | "Page Down" | "D" => (Some("Delta"), false, true),
            "Up" | "Alt+Up" | "Page Up" => (Some("Bravo"), false, true),
            "Home" => (Some("Alpha"), false, true),
            "End" => (Some("Echo"), false, true),
            "Space" | "Alt+Down" | "F4" => (None, true, true),
            _ => (None, false, false),
        };
        let want: Vec<String> = chosen.map(str::to_owned).into_iter().collect();
        assert_eq!(*picked.borrow(), want, "{name}: what it chose");
        assert_eq!(open, opens, "{name}: the list open");
        assert_eq!(captured, captures, "{name}: captured");
    }
    // A held Down chooses again on its repeat, as Qt's does.
    let picked = Picked::default();
    let mut window = Window::new(
        framed(drop_down(&r, &all, all.get(2), &picked)?, None),
        SIZE,
    )?;
    window.focus(ID);
    assert!(repeated(&mut window, key::Named::ArrowDown), "captured");
    assert_eq!(*picked.borrow(), ["Delta"], "a repeat chooses");
    Ok(())
}

/// The open list's keys, as Qt's: Down, Up, End, Home and a letter move
/// its current row, a held key's repeats not; Space does nothing; Enter
/// takes the row, sends it once, closes and still passes on; Escape closes
/// and sends nothing.
#[test]
fn keys() -> TestResult {
    let r = kde();
    let all: Vec<String> = ["Apple", "Banana", "Cherry", "Blueberry"]
        .map(str::to_owned)
        .to_vec();
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
    window.focus(ID);
    let open = |window: &Window<'_>| state(window).is_some_and(|s| s.list.open);
    let current = |window: &Window<'_>| state(window).and_then(|s| s.list.current.get());
    assert!(named(&mut window, key::Named::Space), "Space captured");
    assert!(open(&window), "Space opens");
    assert!(named(&mut window, key::Named::Escape));
    assert!(!open(&window), "Escape closes");
    assert!(
        picked.borrow().is_empty(),
        "Escape sent {:?}",
        picked.borrow()
    );
    let _ = named(&mut window, key::Named::Space);
    let _ = named(&mut window, key::Named::ArrowDown);
    assert_eq!(current(&window), Some(0));
    let _ = named(&mut window, key::Named::Space);
    assert!(open(&window), "Space leaves the list open");
    assert_eq!(current(&window), Some(0), "Space moves nothing");
    let _ = repeated(&mut window, key::Named::ArrowDown);
    assert_eq!(current(&window), Some(0), "a repeat moves nothing");
    let _ = named(&mut window, key::Named::End);
    assert_eq!(current(&window), Some(3));
    let _ = named(&mut window, key::Named::Home);
    assert_eq!(current(&window), Some(0));
    let _ = named(&mut window, key::Named::ArrowUp);
    assert_eq!(current(&window), Some(0), "Up stops at the first row");
    let _ = letter(&mut window, "b");
    assert_eq!(current(&window), Some(1));
    let _ = letter(&mut window, "B");
    assert_eq!(current(&window), Some(3));
    assert!(
        !named(&mut window, key::Named::Enter),
        "Enter passes on to the window"
    );
    assert!(!open(&window), "Enter closes");
    assert_eq!(*picked.borrow(), ["Blueberry"]);
    Ok(())
}

/// What a drop-down in an open dialog of `r` and the dialog's default button
/// send for a row chosen by `to` and Enter in the open list: of "one" and
/// of "Custom…", which asks the application for something. The dialog's
/// rule is `QDialog`, whose Enter presses the default button.
fn enter_in_a_dialog(
    r: &ResolvedTheme,
    to: key::Named,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    const ROWS: [&str; 2] = ["one", "Custom…"];
    // A dialog whose Enter presses the default button, Qt Widgets' rule.
    let mut ruled = r.clone();
    ruled.dialog.interaction = Some(native_theme::DialogInteraction::QDialog);
    let r = &ruled;
    let own = DropDown::new(r, &ROWS[..], ROWS.first(), |row: &str| row.to_owned())?
        .asks(|row| *row == "Custom…")
        .id(ID);
    let accept = Button::new(r, ButtonKind::Default, iced_widget::text("OK"))?
        .on_press_maybe(Some("OK".to_owned()));
    let behind = iced_widget::Space::new()
        .width(Length::Fill)
        .height(Length::Fill);
    let dialog: Element<'_, String, Theme, iced::Renderer> = Dialog::new(r, behind, own)?
        .footer([accept])
        .open(true)
        .id("dialog")
        .into();
    let mut renderer = renderer()?;
    let mut ui = UserInterface::build(dialog, SIZE, Cache::new(), &mut renderer);
    let mut messages = Vec::new();
    let mut send = |ui: &mut UserInterface<'_, _, _, _>, renderer: &mut _, event| {
        let _ = ui.update(
            &[event],
            mouse::Cursor::Unavailable,
            renderer,
            &mut clipboard::Null,
            &mut messages,
        );
    };
    let start = Instant::now();
    for at in [start, start + Duration::from_secs(1)] {
        let frame = Event::Window(window::Event::RedrawRequested(at));
        send(&mut ui, &mut renderer, frame);
    }
    ui.operate(
        &renderer,
        &mut widget::operation::focusable::focus::<()>(widget::Id::new(ID)),
    );
    for key in [key::Named::Space, to, key::Named::Enter] {
        let event = key_event(keyboard::Key::Named(key), None, false);
        send(&mut ui, &mut renderer, event);
    }
    // The button the dialog accepted by sends its message in the next frame.
    let frame = window::Event::RedrawRequested(start + Duration::from_secs(2));
    send(&mut ui, &mut renderer, Event::Window(frame));
    Ok(messages)
}

/// The Enter that takes a row of the open list accepts the dialog behind it
/// where the theme says it reaches the parent, as kde-breeze does (K185),
/// not where the theme says nothing, and never on a row that asks the
/// application for something. One that states no combo box model
/// (`combo_box.interaction`), adwaita without its own, takes none of the
/// keys: Space opens nothing, and Enter reaches the dialog.
#[test]
fn enter_on_a_row_reaches_the_dialog_where_the_theme_says_so() -> TestResult {
    let kde = kde();
    let mut adwaita = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    adwaita.combo_box.list_enter_reaches_parent = None;
    adwaita.combo_box.interaction = None;
    let mut unstated = adwaita.clone();
    unstated.combo_box.interaction = kde.combo_box.interaction;
    let home = key::Named::Home;
    let end = key::Named::End;
    assert_eq!(enter_in_a_dialog(&kde, home)?, ["one", "OK"]);
    assert_eq!(enter_in_a_dialog(&kde, end)?, ["Custom…"]);
    assert_eq!(enter_in_a_dialog(&unstated, home)?, ["one"]);
    assert_eq!(enter_in_a_dialog(&unstated, end)?, ["Custom…"]);
    assert_eq!(enter_in_a_dialog(&adwaita, home)?, ["OK"]);
    Ok(())
}

/// A press on a row takes it; a press on the field while the list is open
/// closes it and opens nothing; a press elsewhere closes it.
#[test]
fn the_pointer_takes_a_row_and_closes() -> TestResult {
    let r = kde();
    let all = options(4);
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let open = |window: &Window<'_>| state(window).is_some_and(|s| s.list.open);
    let _ = press(&mut window, at.center());
    assert!(open(&window));
    let _ = press(&mut window, at.center());
    assert!(!open(&window), "a press on the field closes");
    let _ = press(&mut window, at.center());
    let _ = press(&mut window, Point::new(390.0, 390.0));
    assert!(!open(&window), "a press elsewhere closes");
    let _ = press(&mut window, at.center());
    let (_, area) = list(&mut window).ok_or("no list")?;
    let height = area.height / 4.0;
    let _ = press(
        &mut window,
        Point::new(area.center_x(), area.y + 2.5 * height),
    );
    assert!(!open(&window), "a row taken closes");
    assert_eq!(*picked.borrow(), ["Option 3"]);
    Ok(())
}

/// A disabled drop-down is no Tab stop, opens on nothing, and is drawn
/// `combo_box.field(DISABLED)`, without the shadow (D31).
#[test]
fn disabled() -> TestResult {
    let r = kde();
    let all = options(4);
    let picked = Picked::default();
    let ours = drop_down(&r, &all, None, &picked)?.enabled(false);
    let mut window = Window::new(framed(ours, None), SIZE)?;
    window.operate_chained(widget::operation::focusable::focus_next());
    assert_eq!(window.focused(), None, "a Tab stop");
    let at = field(&window).ok_or("no field")?;
    let _ = press(&mut window, at.center());
    assert!(list(&mut window).is_none(), "opened");
    let look = drop_down_look(&r)?;
    let fill = look
        .field(false, false, 0, 0, None)
        .and_then(|field| field.field.fill())
        .ok_or("no disabled fill")?;
    let pixels = shot(&mut window);
    assert!(near(
        px(&pixels, at.x + 3.0, at.center_y()),
        over(Color::WHITE, fill),
        1.0
    ));
    assert_eq!(
        px(&pixels, at.center_x(), at.y + at.height + 0.5),
        Some(WHITE),
        "a shadow"
    );
    Ok(())
}

/// The field's shadow shows at rest and hovered and not while the list is
/// open, under the pointer, pressed or focused alike (D31). A focus taken
/// by a key is `FOCUS_VISIBLE`, by the pointer not.
#[test]
fn field_states() -> TestResult {
    let r = kde();
    let look = drop_down_look(&r)?;
    for p in 0..POINTER.len() {
        for f in 0..FOCUS.len() {
            let open = look.field(true, true, p, f, None).ok_or("no open look")?;
            assert!(!open.field.draws_shadow(), "open, pointer {p}, focus {f}");
        }
    }
    let [rest, hovered] = [0, 1].map(|p| look.field(true, false, p, 0, None));
    let [rest, hovered] = [
        rest.ok_or("no look at rest")?,
        hovered.ok_or("no hovered look")?,
    ];
    assert!(rest.field.draws_shadow(), "at rest");
    assert!(hovered.field.draws_shadow(), "hovered");
    let all = options(4);
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
    let at = drawn_field(&window, &r).ok_or("no field")?;
    let below = |window: &mut Window<'_>| {
        let pixels = shot(window);
        px(&pixels, at.center_x(), at.y + at.height + 0.5)
    };
    assert_ne!(below(&mut window), Some(WHITE), "no shadow at rest");
    let _ = press(&mut window, at.center());
    let s = state(&window).ok_or("no state")?;
    assert!(s.list.open && s.focus.field && !s.focus.by_key);
    assert_eq!(s.focus_index(), 1);
    let mut window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
    let tab = key_event(keyboard::Key::Named(key::Named::Tab), None, false);
    let _ = send(&mut window, tab, mouse::Cursor::Unavailable);
    window.operate_chained(widget::operation::focusable::focus_next());
    assert_eq!(window.focused(), Some(widget::Id::new(ID)));
    let s = state(&window).ok_or("no state")?;
    assert_eq!(s.focus_index(), 2, "a focus by Tab is FOCUS_VISIBLE");
    // K949: the focus the window gives back is no Tab's.
    for event in [
        iced_core::window::Event::Unfocused,
        iced_core::window::Event::Focused,
    ] {
        let _ = send(
            &mut window,
            Event::Window(event),
            mouse::Cursor::Unavailable,
        );
    }
    let s = state(&window).ok_or("no state")?;
    assert!(s.focus.field && s.focus.window);
    assert_eq!(s.focus_index(), 1, "the window's focus regained");
    Ok(())
}

/// `on_open` is sent when the list opens, `on_close` when it closes, here
/// by Escape in the list, with the Escape itself, and only once.
#[test]
fn opening_and_closing_are_told() -> TestResult {
    let r = kde();
    let all = options(4);
    let picked = Picked::default();
    let ours = drop_down(&r, &all, None, &picked)?.on_open(()).on_close(());
    let mut window = Window::new(framed(ours, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let cursor = mouse::Cursor::Available(at.center());
    let opened = window.event(
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
        cursor,
    );
    assert_eq!(opened.published, 1, "on_open");
    let (_, closed) = send_told(
        &mut window,
        key_event(keyboard::Key::Named(key::Named::Escape), None, false),
        cursor,
    );
    assert_eq!(closed, 1, "on_close with the Escape");
    let again = window.redraw_at(iced_core::time::Instant::now());
    assert_eq!(again.published, 0, "told twice");
    Ok(())
}

/// A list whose texts the application changes while it is open keeps its
/// current row among them and is as wide as the new widest text.
#[test]
fn a_list_filtered_while_open_keeps_its_current_row() -> TestResult {
    let r = kde();
    let look = drop_down_look(&r)?;
    let size = look.list.text_size.ok_or("no row text size")?;
    let line = look.row_line(size);
    let long = vec![
        "Option 1".to_owned(),
        "A much longer option text".to_owned(),
    ];
    let short = vec!["A".to_owned()];
    let font = iced::Font::DEFAULT;
    let mut state = ListState::<Paragraph>::new();
    state.open_on(Some(1), &long, font, size, line);
    let wide = state.widest;
    state.measure(&short, font, size, line);
    assert_eq!(
        state.current.get(),
        Some(0),
        "the current row kept among the rows"
    );
    assert!(
        state.widest < wide,
        "measured again: {} against {wide}",
        state.widest
    );
    state.measure(&[], font, size, line);
    assert_eq!(state.current.get(), None, "no row left");
    Ok(())
}

/// The arrow is `marks.arrow` written at `combo_box.chevron`'s size,
/// centred in the arrow's column at the field's end, in the chevron's
/// colour: its darkest pixel in the column is that colour. Under
/// kde-breeze the column's centre is 12 from the widget's trailing edge,
/// 11 from the visible field's (K250), in both directions.
#[test]
fn the_arrow_is_drawn_in_its_column() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        the_arrow_is_drawn_in_its_column_in(&r, direction)?;
    }
    Ok(())
}

fn the_arrow_is_drawn_in_its_column_in(r: &ResolvedTheme, direction: Direction) -> TestResult {
    let look = drop_down_look(r)?;
    assert!(look.arrow.is_some(), "kde-breeze's arrow is not written");
    let all = options(4);
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(r, &all, None, &picked)?, None), SIZE)?;
    let widget = field(&window).ok_or("no field")?;
    let at = drawn_field(&window, r).ok_or("no drawn field")?;
    let size = look.text_size.ok_or("no size")?;
    let width = look.column(size);
    let column = look.column_in(at, size);
    let centre = column.x + width / 2.0;
    let from_edge = match direction {
        Direction::Rtl => centre - widget.x,
        _ => widget.x + widget.width - centre,
    };
    assert_eq!(
        from_edge, 12.0,
        "{direction:?}: the arrow's centre from the widget's edge (K250)"
    );
    let column_x = column.x;
    let pixels = shot(&mut window);
    let darkest = |x0: f32, x1: f32| {
        let mut darkest: Option<[u8; 3]> = None;
        let mut x = x0;
        while x < x1 {
            for y in (at.y as usize + 3)..(at.y + at.height) as usize - 3 {
                if let Some(p) = px(&pixels, x, y as f32) {
                    let sum = |p: [u8; 3]| p.iter().map(|&c| u32::from(c)).sum::<u32>();
                    if darkest.is_none_or(|d| sum(p) < sum(d)) {
                        darkest = Some(p);
                    }
                }
            }
            x += 1.0;
        }
        darkest
    };
    let rest = look.field(true, false, 0, 0, None).ok_or("no field look")?;
    let color = rest.arrow.color.ok_or("no arrow colour")?;
    assert!(
        near(darkest(column_x, column_x + width), color, 24.0),
        "{:?}",
        darkest(column_x, column_x + width)
    );
    Ok(())
}

/// K250: a drop-down that sizes itself to its rows is its leading line and
/// padding, its widest text and `combo_box.text_end_room` wide: under
/// kde-breeze, in both directions, the widest text and 36 (6 before it, the
/// line 1 and the padding 5, and 30 after it); where the theme states no
/// room (Adwaita), its widest text, its padding and the arrow's column, as
/// iced's `PickList`.
#[test]
fn a_drop_down_sized_to_its_rows_ends_its_room_after_the_text() -> TestResult {
    let mut all = options(3);
    all.push("A wider option".to_owned());
    let face = not_static_noto_sans()?;
    let mut stated = 0;
    for preset in [Preset::KdeBreeze, Preset::Adwaita] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let r = native_theme::Theme::preset(preset)
                .resolve(&ThemeContext::light().with_direction(direction));
            let look = drop_down_look(&r)?;
            let picked = Picked::default();
            let window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
            let at = drawn_field(&window, &r).ok_or("no field")?;
            let widest = state(&window)
                .ok_or("no state")?
                .measured
                .iter()
                .map(paragraph::Plain::min_width)
                .fold(0.0, f32::max);
            let pad = look.padding;
            let leading = if look.rtl { pad.right } else { pad.left };
            let size = match look.text_size {
                Some(size) => size,
                None => window.renderer.default_size().0,
            };
            if preset == Preset::KdeBreeze {
                stated += 1;
                if let Some(reason) = &face {
                    println!("skipped: kde-breeze, {direction:?}: {reason}");
                    continue;
                }
                // Each row's text as Qt measures it (K251); the empty
                // placeholder has no glyph to measure.
                let widest = state(&window)
                    .ok_or("no state")?
                    .measured
                    .iter()
                    .take(all.len())
                    .map(|plain| bounding::text_width(plain.raw(), 1.0).ok_or("not measured"))
                    .try_fold(0.0, |widest: f32, width| {
                        width.map(|width| widest.max(width))
                    })?;
                assert_eq!(
                    leading, 6.0,
                    "{direction:?}: K250's leading line and padding"
                );
                assert_eq!(
                    at.width,
                    widest + 36.0,
                    "{direction:?}: K250, widest {widest}"
                );
                continue;
            }
            assert_eq!(r.combo_box.text_end_room, None, "{preset:?}");
            let want = widest + pad.left + pad.right + look.column(size);
            let want = look
                .min
                .first()
                .copied()
                .flatten()
                .map_or(want, |min| want.max(min));
            assert_eq!(at.width, want, "{preset:?}, {direction:?}, widest {widest}");
        }
    }
    assert_eq!(stated, 2, "kde-breeze states the room");
    Ok(())
}

/// K250 at 10 pt (kde-measure/combo-width, `out_light_x1.txt`): a
/// kde-breeze drop-down with no rows sizes itself by 7 times the advance of
/// "x", 49, so its visible box is 49 and 36; a placeholder counts as one
/// more row: under a wider placeholder it is as wide as with that text for
/// its one row. With no rows and a placeholder, the wider of the two: the
/// placeholder where it is wider than the 49 ("Wide item"), else the 49
/// ("H"). The 7 x is Qt's (K762): under kde-breeze's data with
/// `typography.text_metrics` unstated, a drop-down with no rows is as wide
/// as its placeholder, with that text for its one row.
#[test]
fn a_kde_drop_down_counts_no_rows_and_its_placeholder_as_k250_says() -> TestResult {
    let r = kde();
    let width_of = |r: &ResolvedTheme,
                    rows: &[&str],
                    placeholder: &str|
     -> Result<f32, Box<dyn std::error::Error>> {
        let all: Vec<String> = rows.iter().map(|row| (*row).to_owned()).collect();
        let picked = Picked::default();
        let ours = drop_down(r, &all, None, &picked)?.placeholder(placeholder);
        let window = Window::new(framed(ours, None), SIZE)?;
        Ok(drawn_field(&window, r).ok_or("no field")?.width)
    };
    let width = |rows: &[&str], placeholder: &str| width_of(&r, rows, placeholder);
    let mut plain = kde();
    plain.typography.text_metrics = None;
    assert_eq!(
        width_of(&plain, &[], "H")?,
        width_of(&plain, &["H"], "")?,
        "no rows, not Qt's measure"
    );
    assert!(width_of(&plain, &["H"], "")? < 49.0 + 36.0, "no 7 x");
    assert_eq!(
        width(&["H"], "Wide item")?,
        width(&["Wide item"], "")?,
        "the placeholder as a row"
    );
    let wide = width(&["Wide item"], "")?;
    assert_eq!(
        width(&[], "Wide item")?,
        wide,
        "no rows, a wider placeholder"
    );
    // The 49 and the widths compared with it are Noto Sans's, as Qt
    // measures them.
    if let Some(reason) = not_static_noto_sans()? {
        println!("skipped: K250's widths: {reason}");
        return Ok(());
    }
    assert_eq!(width(&[], "")?, 49.0 + 36.0, "no rows");
    assert!(wide > 49.0 + 36.0, "\"Wide item\" {wide}");
    assert_eq!(
        width(&[], "H")?,
        49.0 + 36.0,
        "no rows, a narrower placeholder"
    );
    Ok(())
}

/// A paragraph of `text` in Noto Sans at kde-breeze's combo box label
/// size, 10 pt, laid out as the drop-down lays its texts, and the families
/// of the faces its glyphs come from.
pub(crate) fn noto_sans(
    text: &str,
) -> Result<(Paragraph, Vec<String>), Box<dyn std::error::Error>> {
    shaped_in(text, "Noto Sans")
}

/// [`noto_sans`] in the family `family`.
pub(crate) fn shaped_in(
    text: &str,
    family: &'static str,
) -> Result<(Paragraph, Vec<String>), Box<dyn std::error::Error>> {
    let look = drop_down_look(&kde())?;
    let size = look.text_size.ok_or("no label size")?;
    shaped_at(text, family, size)
}

/// A label's advance is Qt's, the core's [`native_theme::fonts::qt_advance`]
/// of the line iced shaped: Noto Sans at 12 px gives "H" 569, "Ok" 1009,
/// "Apply" 2023 and "First" 1557 in 1/64 px, as the core's doc reads them.
#[test]
fn a_labels_advance_is_qts() -> TestResult {
    for (text, want) in [("H", 569), ("Ok", 1009), ("Apply", 2023), ("First", 1557)] {
        let (paragraph, families) = shaped_at(text, "Noto Sans", 12.0)?;
        if !families.iter().all(|family| family == "Noto Sans") {
            println!("skipped: drawn in {families:?}");
            return Ok(());
        }
        assert_eq!(bounding::advance(&paragraph), Some(want), "{text:?}");
    }
    Ok(())
}

/// [`shaped_in`] at the size `size`, in pixels.
pub(crate) fn shaped_at(
    text: &str,
    family: &'static str,
    size: f32,
) -> Result<(Paragraph, Vec<String>), Box<dyn std::error::Error>> {
    shaped_as(text, iced_core::Font::with_name(family), size)
}

/// [`shaped_at`] in `font`.
fn shaped_as(
    text: &str,
    font: iced_core::Font,
    size: f32,
) -> Result<(Paragraph, Vec<String>), Box<dyn std::error::Error>> {
    use iced_widget::graphics::text as graphics;
    let look = drop_down_look(&kde())?;
    let paragraph = Paragraph::with_text(line_text(text, size, look.line_box(size), font));
    let mut system = graphics::font_system()
        .write()
        .map_err(|_| "no font system")?;
    let db = system.raw().db();
    let mut families = Vec::new();
    for run in paragraph.buffer().layout_runs() {
        for glyph in run.glyphs {
            let face = db.face(glyph.font_id).ok_or("no face")?;
            families.extend(face.families.iter().map(|(name, _)| name.clone()));
        }
    }
    Ok((paragraph, families))
}

/// Why K251's figures in Noto Sans cannot be checked on this machine, as
/// the core's worked example skips: the face iced's font system draws
/// "Echo" in under Noto Sans is not static Noto Sans Regular; `None` where
/// it is.
pub(crate) fn not_static_noto_sans() -> Result<Option<String>, Box<dyn std::error::Error>> {
    not_static_regular("Echo", "Noto Sans")
}

/// [`not_static_noto_sans`] for `text` in `asked`: the face iced's font
/// system draws it in is not static `asked` Regular; `None` where it is.
pub(crate) fn not_static_regular(
    text: &str,
    asked: &'static str,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    not_drawn_in(text, asked, asked)
}

/// Why `text` asked in the family `asked` is not drawn in a static
/// Regular face of the family `drawn` (a fallback face where the two
/// differ); `None` where it is.
pub(crate) fn not_drawn_in(
    text: &str,
    asked: &'static str,
    drawn: &'static str,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    use iced_widget::graphics::text as graphics;
    use iced_widget::graphics::text::cosmic_text::skrifa::string::StringId;
    use iced_widget::graphics::text::cosmic_text::skrifa::{FontRef, MetadataProvider as _};
    let (paragraph, _) = shaped_in(text, asked)?;
    let id = paragraph
        .buffer()
        .layout_runs()
        .find_map(|run| run.glyphs.first().map(|glyph| glyph.font_id))
        .ok_or("no glyph")?;
    let mut system = graphics::font_system()
        .write()
        .map_err(|_| "no font system")?;
    let system = system.raw();
    let (index, weight) = {
        let info = system.db().face(id).ok_or("no face")?;
        (info.index, info.weight)
    };
    let font = system.get_font(id, weight).ok_or("no font")?;
    let face = FontRef::from_index(font.data(), index).map_err(|error| format!("{error}"))?;
    let named = |id| {
        face.localized_strings(id)
            .english_or_first()
            .map(|name| name.to_string())
    };
    let family = named(StringId::FAMILY_NAME);
    let style = named(StringId::SUBFAMILY_NAME);
    let axes = face.axes().len();
    let fits = family.as_deref() == Some(drawn) && style.as_deref() == Some("Regular");
    Ok((!fits || axes > 0).then(|| {
        format!("the face is {family:?} {style:?} with {axes} axes, not static {drawn} Regular")
    }))
}

/// K251's worked example: "Echo" in Noto Sans at 10 pt (13 px) is 29 wide
/// as Qt measures it, at scales 1 and 1.25 (kde-measure/combo-width,
/// `out_light_x1.25.txt`: box 29), shaped by cosmic-text on iced's font
/// system; skipped where the face is not static Noto Sans Regular.
#[test]
fn echo_is_29_wide_as_k251_works_it_out() -> TestResult {
    if let Some(reason) = not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let (paragraph, families) = noto_sans("Echo")?;
    assert!(
        !families.is_empty() && families.iter().all(|family| family == "Noto Sans"),
        "{families:?}"
    );
    for scale in [1.0, 1.25] {
        assert_eq!(
            bounding::text_width(&paragraph, scale),
            Some(29.0),
            "at {scale}"
        );
    }
    Ok(())
}

/// A text drawn wholly in a face of another family than the one asked
/// for, a fallback face, is not measured by K251's rule, which was measured
/// in the asked face alone: `None`, and the drop-down keeps its advance. A
/// family no face of the font system has falls back for every glyph; so
/// does a CJK word in Noto Sans, which has no CJK glyphs, where the
/// machine's fonts give them.
#[test]
fn a_text_wholly_in_a_fallback_face_is_not_measured_by_k251s_rule() -> TestResult {
    let absent = "No Such Family";
    let (paragraph, families) = shaped_in("Echo", absent)?;
    assert!(
        !families.is_empty() && families.iter().all(|family| family != absent),
        "{families:?}"
    );
    assert_eq!(
        bounding::text_width(&paragraph, 1.0),
        None,
        "in {families:?}"
    );
    let (paragraph, families) = noto_sans("日本語")?;
    println!("the CJK word's glyphs come from {families:?}");
    assert_eq!(
        bounding::text_width(&paragraph, 1.0),
        None,
        "in {families:?}"
    );
    Ok(())
}

/// Qt's widths of texts with a pair Noto Sans kerns across a break
/// cosmic-text shapes the words of apart ("-T", -40 units in 1000), and of
/// two without one, at 9 and 10 pt and scales 1 and 1.25.
const KERNED_ACROSS: &str = include_str!("../../../tests/fixtures/qt-bounding-width-kerned.txt");

/// cosmic-text breaks a word after a hyphen-minus and shapes each word
/// apart, so the pairs Noto Sans kerns across one lose their kerning there;
/// the width is read from the whole line shaped again, as Qt shapes it, and
/// is Qt's for each text of [`KERNED_ACROSS`] at its size and scale.
/// Skipped where the face is not static Noto Sans Regular.
#[test]
fn a_pair_kerned_across_a_word_break_is_measured_as_qt_kerns_it() -> TestResult {
    if let Some(reason) = not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let mut wrong = Vec::new();
    let mut read = 0;
    for row in KERNED_ACROSS
        .lines()
        .filter(|row| !row.starts_with('#') && !row.is_empty())
    {
        let [points, px, scale, qt, text] = row.split('\t').collect::<Vec<_>>()[..] else {
            return Err(format!("not a row: {row:?}").into());
        };
        let (px, scale, qt): (f32, f32, f32) = (px.parse()?, scale.parse()?, qt.parse()?);
        let (paragraph, families) = shaped_at(text, "Noto Sans", px)?;
        assert!(
            !families.is_empty() && families.iter().all(|family| family == "Noto Sans"),
            "{text}: {families:?}"
        );
        let measured = bounding::text_width(&paragraph, scale);
        if measured != Some(qt) {
            wrong.push(format!(
                "{text:?} at {points} pt, {scale}: {measured:?}, Qt {qt}"
            ));
        }
        read += 1;
    }
    assert_eq!(read, 28, "the fixture's rows");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// A line whose characters belong to more than one script is boxed item by
/// item, as Qt shapes it in runs of one script each (K323), where the core
/// splits it (Latin and Greek, both in Noto Sans), and not by K251's rule
/// where the core does not (Latin and kana); its natural width (K257),
/// not measured for such a line, is none. Latin with Common characters
/// (digits, a space, punctuation) is one item.
#[test]
fn a_line_of_two_scripts_is_boxed_by_its_items() -> TestResult {
    if let Some(reason) = not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let (paragraph, families) = noto_sans("Echo \u{3b1}\u{3b2}\u{3b3}")?;
    assert!(
        families.iter().all(|family| family == "Noto Sans"),
        "{families:?}"
    );
    assert!(bounding::text_width(&paragraph, 1.25).is_some());
    assert_eq!(bounding::natural_width(&paragraph, 1.25), None);
    let (paragraph, _) = noto_sans("Echo \u{30a2}")?;
    assert_eq!(bounding::text_width(&paragraph, 1.25), None);
    let (paragraph, _) = noto_sans("Echo 12, (3).")?;
    assert!(bounding::text_width(&paragraph, 1.25).is_some());
    Ok(())
}

/// Qt's widths of texts it lays out as several items, and of K323's strings
/// of one face, in Noto Sans Regular, Bold and Italic (the core's fixture,
/// M45).
const ITEMS: &str = include_str!("../../../tests/fixtures/qt-bounding-width-items.txt");

/// Qt's widths of K323's strings in Adwaita Sans Regular, a face with
/// variation axes drawn at its default instance (the core's fixture, M45).
const ADWAITA_SANS: &str = include_str!("../../../tests/fixtures/qt-width-adwaita.txt");

/// The `fontRevision` and `checkSumAdjustment` of the face iced draws the
/// text of `paragraph` in, its first glyph's, as a fixture's `face` line
/// names them (`0x` and eight hexadecimal digits each).
fn stamp_of(paragraph: &Paragraph) -> Result<(String, String), Box<dyn std::error::Error>> {
    use iced_widget::graphics::text as graphics;
    use iced_widget::graphics::text::cosmic_text::skrifa::FontRef;
    use iced_widget::graphics::text::cosmic_text::skrifa::raw::TableProvider as _;
    let glyph = paragraph
        .buffer()
        .layout_runs()
        .find_map(|run| {
            run.glyphs
                .first()
                .map(|glyph| (glyph.font_id, glyph.font_weight))
        })
        .ok_or("no glyph")?;
    let mut system = graphics::font_system()
        .write()
        .map_err(|_| "no font system")?;
    let system = system.raw();
    let index = system.db().face(glyph.0).ok_or("no face")?.index;
    let font = system.get_font(glyph.0, glyph.1).ok_or("no font")?;
    let face = FontRef::from_index(font.data(), index).map_err(|error| format!("{error}"))?;
    let head = face.head().map_err(|error| format!("{error}"))?;
    Ok((
        format!("0x{:08x}", head.font_revision().to_bits()),
        format!("0x{:08x}", head.checksum_adjustment()),
    ))
}

/// Each face line of `fixture`: its tag, and its `fontRevision` and
/// `checkSumAdjustment`.
fn fixture_faces(fixture: &str) -> Vec<(&str, (String, String))> {
    fixture
        .lines()
        .filter_map(|line| line.strip_prefix("# face\t"))
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let tag = fields.next()?;
            let revision = fields.find_map(|f| f.strip_prefix("fontRevision "))?;
            let checksum = line
                .split('\t')
                .find_map(|f| f.strip_prefix("checkSumAdjustment "))?;
            Some((tag, (revision.to_owned(), checksum.to_owned())))
        })
        .collect()
}

/// K323 (M45): a text Qt lays out as several items is as wide as Qt
/// measures it, each item shaped alone and boxed as Qt boxes it, a U+200F
/// an item of its own; and so is each of K323's strings of one face, in
/// Noto Sans Regular, Bold and Italic at 12, 13 and 18 px and scales 1 and
/// 1.25. A face iced draws that is not the fixture's (its revision and
/// checksum) is skipped.
#[test]
fn texts_of_several_items_are_as_wide_as_qt_measures_them() -> TestResult {
    use iced_core::font::{Style, Weight};
    let faces = fixture_faces(ITEMS);
    assert_eq!(faces.len(), 3, "the fixture's faces");
    let font = |tag: &str| {
        let mut font = iced_core::Font::with_name("Noto Sans");
        match tag {
            "bold" => font.weight = Weight::Bold,
            "italic" => font.style = Style::Italic,
            _ => {}
        }
        font
    };
    let mut wrong = Vec::new();
    let (mut read, mut skipped) = (0, Vec::new());
    for (tag, stamp) in &faces {
        let (paragraph, families) = shaped_as("Echo", font(tag), 13.0)?;
        let drawn = stamp_of(&paragraph)?;
        if !families.iter().all(|family| family == "Noto Sans") || drawn != *stamp {
            skipped.push(format!(
                "{tag}: drawn in {families:?} {drawn:?}, not {stamp:?}"
            ));
            continue;
        }
        for row in ITEMS
            .lines()
            .filter(|row| row.starts_with(&format!("{tag}\t")))
        {
            let fields: Vec<&str> = row.split('\t').collect();
            let [_, _, a, b, c, d, e, f, _, text] = fields[..] else {
                return Err(format!("not a row: {row:?}").into());
            };
            let widths = [a, b, c, d, e, f].map(str::parse::<f32>);
            for (i, (px, scale)) in [(12.0, 1.0), (13.0, 1.0), (18.0, 1.0)]
                .into_iter()
                .chain([(12.0, 1.25), (13.0, 1.25), (18.0, 1.25)])
                .enumerate()
            {
                let qt = widths.get(i).ok_or("no width")?.clone()?;
                let (paragraph, _) = shaped_as(text, font(tag), px)?;
                let measured = bounding::text_width(&paragraph, scale);
                if measured != Some(qt) {
                    wrong.push(format!(
                        "{tag} {text:?} at {px} px, {scale}: {measured:?}, Qt {qt}"
                    ));
                }
                read += 1;
            }
        }
    }
    println!("skipped: {skipped:?}; {read} widths read");
    assert!(
        wrong.is_empty(),
        "{} of {read}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    Ok(())
}

/// K323 (M45): in Adwaita Sans Regular, a face with variation axes iced
/// draws at its default instance (wght 400, opsz at its least, 14), K323's
/// strings are as wide as Qt measures them (K251) and their natural width
/// is Qt's (K257), at 12, 13 and 18 px and scales 1 and 1.25; asked at
/// weight 700, which cosmic-text draws at wght 700, nothing is measured.
/// Skipped where the face iced draws is not the fixture's.
#[test]
fn a_variable_face_at_its_default_instance_is_measured_as_qt_measures_it() -> TestResult {
    let faces = fixture_faces(ADWAITA_SANS);
    let [(_, stamp)] = faces.as_slice() else {
        return Err("the fixture's face".into());
    };
    let font = iced_core::Font::with_name("Adwaita Sans");
    let (paragraph, families) = shaped_as("Echo", font, 13.0)?;
    let drawn = stamp_of(&paragraph)?;
    if !families.iter().all(|family| family == "Adwaita Sans") || drawn != *stamp {
        println!("skipped: drawn in {families:?} {drawn:?}, not {stamp:?}");
        return Ok(());
    }
    let mut wrong = Vec::new();
    let mut read = 0;
    for row in ADWAITA_SANS
        .lines()
        .filter(|row| row.starts_with("adwaita\t"))
    {
        let fields: Vec<&str> = row.split('\t').collect();
        let [_, a, b, c, d, e, f, _, text] = fields[..] else {
            return Err(format!("not a row: {row:?}").into());
        };
        for (px, bounding_qt, natural_qt) in [(12.0, a, d), (13.0, b, e), (18.0, c, f)] {
            let (bounding_qt, natural_qt): (f32, f32) = (bounding_qt.parse()?, natural_qt.parse()?);
            let (paragraph, _) = shaped_as(text, font, px)?;
            for scale in [1.0, 1.25] {
                let measured = (
                    bounding::text_width(&paragraph, scale),
                    bounding::natural_width(&paragraph, scale),
                );
                if measured != (Some(bounding_qt), Some(natural_qt)) {
                    wrong.push(format!(
                        "{text:?} at {px} px, {scale}: {measured:?}, Qt {bounding_qt}, {natural_qt}"
                    ));
                }
                read += 1;
            }
        }
    }
    assert_eq!(read, 30, "the fixture's widths");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let mut bold = font;
    bold.weight = iced_core::font::Weight::Bold;
    let (paragraph, _) = shaped_as("Echo", bold, 13.0)?;
    assert_eq!(bounding::text_width(&paragraph, 1.0), None, "at wght 700");
    Ok(())
}

/// Each text is measured as Qt measures it (K251) once while its paragraph
/// stays: a later layout keeps what was found, a refused text's `None`
/// included, and takes the advance, up to a whole pixel, for that; a text
/// that changed is measured again. Where the theme states no
/// `combo_box.text_end_room` (Adwaita) no text is measured.
#[test]
fn a_drop_down_measures_each_text_once_while_its_paragraph_stays() -> TestResult {
    type Widths = Vec<Option<Option<f32>>>;
    let widths = |window: &Window<'_>| -> Result<Widths, &str> {
        Ok(state(window).ok_or("no state")?.widths.clone())
    };
    let advance = |window: &Window<'_>| -> Result<f32, &str> {
        let state = state(window).ok_or("no state")?;
        Ok(state.measured.first().ok_or("no row")?.min_width())
    };
    let (first, second) = (vec!["Echo".to_owned()], vec!["Wolf".to_owned()]);
    let r = kde();
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(&r, &first, None, &picked)?, None), SIZE)?;
    let found = widths(&window)?;
    assert!(
        matches!(found.as_slice(), [Some(_), Some(None)]),
        "the row and the empty placeholder, each measured once: {found:?}"
    );
    // What a refused text keeps, in place of the row's own width: kept on
    // the next layout, which takes the advance.
    state_mut::<State<Paragraph>>(&mut window.tree)
        .ok_or("no state")?
        .widths = vec![Some(None), Some(None)];
    window.relayout();
    assert_eq!(widths(&window)?, vec![Some(None), Some(None)]);
    let want = advance(&window)?.ceil() + 36.0;
    assert_eq!(drawn_field(&window, &r).ok_or("no field")?.width, want);
    window.rebuild(framed(drop_down(&r, &second, None, &picked)?, None));
    let row = state(&window)
        .ok_or("no state")?
        .measured
        .first()
        .map(|plain| bounding::text_width(plain.raw(), 1.0));
    // Only a width found tells the new text's measure from the refused one
    // kept: Qt's measure finds one in Noto Sans.
    let face = not_static_noto_sans()?;
    match &face {
        Some(reason) => println!("skipped: Wolf measured again: {reason}"),
        None => assert!(matches!(row, Some(Some(_))), "Wolf: {row:?}"),
    }
    assert_eq!(widths(&window)?.first().copied(), Some(row), "Wolf");

    let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    assert_eq!(r.combo_box.text_end_room, None);
    let window = Window::new(framed(drop_down(&r, &first, None, &picked)?, None), SIZE)?;
    assert_eq!(widths(&window)?, vec![None, None]);

    // kde-breeze's room with `typography.text_metrics` unstated: no text is
    // measured as Qt's, the room is laid after the text's own advance; and
    // a drop-down that measured as Qt's measures so no more once the theme
    // does not.
    let mut plain = kde();
    plain.typography.text_metrics = None;
    let mut window = Window::new(
        framed(drop_down(&plain, &first, None, &picked)?, None),
        SIZE,
    )?;
    assert_eq!(widths(&window)?, vec![None, None], "not Qt's");
    let want = advance(&window)? + 36.0;
    assert_eq!(drawn_field(&window, &plain).ok_or("no field")?.width, want);
    let qt = kde();
    window.rebuild(framed(drop_down(&qt, &first, None, &picked)?, None));
    match &face {
        Some(reason) => println!("skipped: Qt's again: {reason}"),
        None => assert!(
            matches!(widths(&window)?.first(), Some(Some(Some(_)))),
            "Qt's again"
        ),
    }
    window.rebuild(framed(drop_down(&plain, &first, None, &picked)?, None));
    assert_eq!(widths(&window)?, vec![None, None], "Qt's dropped");
    Ok(())
}

/// K250's texts at 10 pt as Qt measures them (K251): "H" 8, "Echo" 29,
/// "Wide item" 62, "A longer item, number 12" 156, "Wolf" 30, "jiffy" 24;
/// a kde-breeze drop-down in Noto Sans with one of them for its one row is
/// that and 36 wide, and one with no rows under the placeholder "Wide item"
/// 62 and 36; each at scales 1 and 1.25 (`out_light_x1.25.txt`: the same
/// boxes), the drop-down laid out at the scale stated; skipped where the
/// face is not static Noto Sans Regular.
#[test]
fn k250s_texts_are_as_wide_as_qt_measures_them() -> TestResult {
    if let Some(reason) = not_static_noto_sans()? {
        println!("skipped: {reason}");
        return Ok(());
    }
    let readings = [
        ("H", 8.0),
        ("Echo", 29.0),
        ("Wide item", 62.0),
        ("A longer item, number 12", 156.0),
        ("Wolf", 30.0),
        ("jiffy", 24.0),
    ];
    let r = kde();
    let width =
        |rows: &[&str], placeholder: &str, scale: f32| -> Result<f32, Box<dyn std::error::Error>> {
            let all: Vec<String> = rows.iter().map(|row| (*row).to_owned()).collect();
            let picked = Picked::default();
            let ours = drop_down(&r, &all, None, &picked)?
                .placeholder(placeholder)
                .font(iced_core::Font::with_name("Noto Sans"));
            let window =
                crate::scale::with_scale(Some(scale), || Window::new(framed(ours, None), SIZE))?;
            Ok(drawn_field(&window, &r).ok_or("no field")?.width)
        };
    let mut wrong = Vec::new();
    for scale in [1.0, 1.25] {
        for (text, qt) in readings {
            let (paragraph, families) = noto_sans(text)?;
            assert!(
                families.iter().all(|family| family == "Noto Sans"),
                "{families:?}"
            );
            let measured = bounding::text_width(&paragraph, scale);
            let field = width(&[text], "", scale)?;
            if measured != Some(qt) || field != qt + 36.0 {
                wrong.push(format!(
                    "{text:?} at {scale}: {measured:?}, the field {field}; K251 {qt}"
                ));
            }
        }
        assert_eq!(width(&[], "Wide item", scale)?, 62.0 + 36.0, "at {scale}");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// A drop-down laid out without a [`crate::widgets::window_scale`]
/// measures its texts at 1; laid out under one that states 1.25, again at
/// 1.25, and under one at 1 again at 1; while the scale stays, nothing is
/// measured again.
#[test]
fn a_drop_down_measures_its_texts_again_at_the_scale_its_layout_states() -> TestResult {
    let r = kde();
    let picked = Picked::default();
    let rows = vec!["Echo".to_owned()];
    let mut window = Window::new(framed(drop_down(&r, &rows, None, &picked)?, None), SIZE)?;
    let measured_at = |window: &Window<'_>| state(window).map(|state| state.measured_at);
    assert_eq!(measured_at(&window), Some(Some(1.0)));
    for scale in [1.25, 1.0] {
        crate::scale::with_scale(Some(scale), || window.relayout());
        assert_eq!(measured_at(&window), Some(Some(scale)));
        let widths = state(&window).map(|state| state.widths.clone());
        assert!(
            widths.is_some_and(|widths| widths.iter().all(Option::is_some)),
            "measured at {scale}"
        );
        // A refused width planted: kept while the scale stays.
        if let Some(state) = state_mut::<State<Paragraph>>(&mut window.tree) {
            state.widths = vec![Some(None), Some(None)];
        }
        crate::scale::with_scale(Some(scale), || window.relayout());
        assert_eq!(
            state(&window).map(|state| state.widths.clone()),
            Some(vec![Some(None), Some(None)]),
            "at {scale}, kept"
        );
    }
    Ok(())
}

/// A stated `combo_box.text_end_room` that leaves less than the trailing
/// padding and the arrow's column after the widest text would lay that
/// text under the arrow: the drop-down reports it, in both directions; so
/// it does a room that is negative or not finite, which is no width at all,
/// rather than size itself as iced's `PickList` does. The resolver keeps a
/// patched 10 and -1 and drops a patched NaN, so the resolved theme is
/// given the ones not finite itself.
#[test]
fn a_room_after_the_text_narrower_than_the_arrow_is_reported() -> TestResult {
    let all = options(3);
    let rooms = [10.0, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY];
    for (direction, stated) in [Direction::Ltr, Direction::Rtl]
        .into_iter()
        .flat_map(|direction| rooms.map(|room| (direction, room)))
    {
        let context = ThemeContext::light().with_direction(direction);
        let r = if stated.is_finite() {
            let room = native_theme::ComboBoxPatch::new().text_end_room(stated);
            let patch =
                ThemePatch::new().widget_rules(native_theme::WidgetPatchMap::new().combo_box(room));
            let r = native_theme::Theme::preset(Preset::KdeBreeze)
                .with_patch(patch)
                .resolve(&context);
            assert_eq!(r.combo_box.text_end_room, Some(stated));
            r
        } else {
            let mut r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
            r.combo_box.text_end_room = Some(stated);
            r
        };
        let picked = Picked::default();
        match drop_down(&r, &all, None, &picked) {
            Err(error) => assert_eq!(error, crate::Unmapped("combo_box.text_end_room")),
            Ok(_) => return Err(format!("{direction:?}: a room of {stated} taken").into()),
        }
    }
    Ok(())
}

/// Where the theme states neither the arrow's column, a written arrow, the
/// chevron's size nor the label's, the arrow's column waits for the
/// renderer's text size: a stated `combo_box.text_end_room` narrower than
/// the field's trailing padding alone is reported, in both directions, and
/// one as wide as that padding is taken. Every preset states the chevron's
/// size, so the look is adwaita's (no column, no written arrow) with the
/// chevron's and the label's sizes taken out.
#[test]
fn a_room_narrower_than_the_padding_is_reported_where_no_column_is_known() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let context = ThemeContext::light().with_direction(direction);
        let r = native_theme::Theme::preset(Preset::Adwaita).resolve(&context);
        let mut look = drop_down_look(&r)?;
        look.column = None;
        look.arrow = None;
        look.arrow_size = None;
        look.text_size = None;
        assert_eq!(look.column_of(look.text_size), None, "{direction:?}");
        let trailing = if direction == Direction::Rtl {
            look.padding.left
        } else {
            look.padding.right
        };
        assert!(
            trailing > 1.0,
            "{direction:?}: a trailing padding of {trailing}"
        );
        look.text_end_room = Some(trailing - 1.0);
        assert_eq!(
            room_after_text(&look),
            Err(crate::Unmapped("combo_box.text_end_room")),
            "{direction:?}"
        );
        look.text_end_room = Some(trailing);
        assert_eq!(room_after_text(&look), Ok(()), "{direction:?}");
    }
    Ok(())
}

/// Below scale 1 the open list's panel is a window of its own, laid by rule
/// WIN: from the device pixel r(s × x), r(s × width) device pixels wide
/// (K132-cont: 150 wide is 113 device pixels at 0.75), where a child's span
/// would end one short at 0.75 from x 9 (r(s × x + s × width) = 119).
/// At 0.5 Qt's pen on the panel's first and last pixel is 2 steps from the
/// shadow beside it, so there the pixels outside the line differ from it by
/// more than 1 step; those inside it, and at the other scales those outside
/// it, by more than 4.
#[test]
fn below_one_the_lists_panel_is_laid_as_a_window() -> TestResult {
    let r = kde();
    let all = options(3);
    let picked = Picked::default();
    let element: El<'_> =
        iced_widget::container(drop_down(&r, &all, None, &picked)?.width(Length::Fixed(150.0)))
            .padding(9.0)
            .into();
    let mut window = Window::new(element, SIZE)?;
    let at = drawn_field(&window, &r).ok_or("no field")?;
    let _ = press(&mut window, at.center());
    let (panel, _) = list(&mut window).ok_or("no list after a press")?;
    assert_eq!((panel.x, panel.width), (9.0, 150.0));
    let _ = shot(&mut window);
    for (scale, wide) in [(0.75_f32, 113_u32), (0.6, 90), (0.5, 75)] {
        let shot = crate::scale::with_qt_scale(Some(scale), || {
            drawn_at(&mut window, mouse::Cursor::Unavailable, scale)
        });
        let first = (scale * panel.x + 0.5).floor() as u32;
        let row = (scale * (panel.y + panel.height - 5.0)) as u32;
        let at = |x: u32| window.pixel(&shot, scale, x, row);
        let line = at(first)
            .map(|[r, g, b]| Color::from_rgb8(r, g, b))
            .ok_or("no pixel")?;
        let last = first + wide - 1;
        assert!(
            near(at(last), line, 1.0),
            "at {scale}: the line on {first} and {last}"
        );
        let outside = if scale > 0.5 { 4.0 } else { 1.0 };
        for (beside, apart) in [
            (first - 1, outside),
            (first + 1, 4.0),
            (last - 1, 4.0),
            (last + 1, outside),
        ] {
            assert!(
                !near(at(beside), line, apart),
                "at {scale}: {beside} not the line: {:?}, the line {line:?}",
                at(beside)
            );
        }
    }
    Ok(())
}
