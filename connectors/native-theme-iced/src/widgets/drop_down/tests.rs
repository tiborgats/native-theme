use std::cell::RefCell;
use std::rc::Rc;

use iced::advanced::renderer::Headless as _;
use iced_core::keyboard::key;
use iced_core::text::{Paragraph as _, Renderer as _};
use iced_core::{Renderer as _, clipboard};
use native_theme::{ComboBoxRule, Edges, PartPatch, Preset, ThemeContext, ThemePatch};

use super::*;
use crate::widgets::text_field::tests::{El, TestResult, Window, kde};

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
        over_list = cursor.is_over(node.bounds());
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
    if captured {
        if invalid {
            window.relayout();
        }
        return true;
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
    handled.captured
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
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::default(),
        text: text.map(Into::into),
        repeat,
    })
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
fn over(under: Color, color: Color) -> Color {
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

/// The window drawn with its open list over it, at scale 1 over white.
pub(crate) fn shot(window: &mut Window<'_>) -> Vec<u8> {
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
            overlay.as_overlay().draw(
                renderer,
                &Theme::Light,
                &style,
                Layout::new(&node),
                mouse::Cursor::Unavailable,
            );
        });
    }
    let physical = Size::new(window.size.width as u32, window.size.height as u32);
    window.renderer.screenshot(physical, 1.0, Color::WHITE)
}

/// kde-breeze's list: 30 px rows (an 18 px line box, Qt's whole pixels,
/// and 6 above and below, K132), the panel's padding −1 and its 1 px line
/// (K131) putting the first row's top at the panel's outer top and the
/// rows from its outer left to its outer right; ten rows shown of twelve
/// (`combo_box.max_rows`), the panel 300 px tall, right below the field
/// and 1 px past it at each side (the list's margin −1 at the sides, 0 on
/// top: Qt's popup is the widget's width, its frame 1 in, measured
/// 2026-12-15); the rest scrolls.
#[test]
fn rows_are_30_and_reach_the_outer_edge() -> TestResult {
    let r = kde();
    let all = options(12);
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    assert_eq!(at.height, 30.0, "the field's height (U80)");
    assert!(list(&mut window).is_none(), "open before a press");
    let _ = press(&mut window, at.center());
    let (panel, area) = list(&mut window).ok_or("no list after a press")?;
    assert_eq!(
        panel,
        Rectangle::new(
            Point::new(at.x - 1.0, at.y + at.height),
            Size::new(at.width + 2.0, 300.0)
        )
    );
    assert_eq!(area, panel, "the rows from the panel's outer edge");
    let look = drop_down_look(&r)?;
    let size = look.list.text_size.ok_or("no row text size")?;
    assert_eq!(look.row_height(size), 30.0);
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
    let at = field(&window).ok_or("no field")?;
    assert_eq!(at.y + at.height, SIZE.height - 40.0);
    let _ = press(&mut window, at.center());
    let (panel, _) = list(&mut window).ok_or("no list")?;
    assert_eq!(panel.y + panel.height, at.y);
    assert_eq!(panel.height, 300.0);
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

/// kde-breeze states the combo box's list: the panel is
/// `combo_box.list(NONE)`, as wide as the field, ten rows at most. adwaita
/// states none: the menu's panel and items, all rows, as wide as the widest
/// row and no narrower than the field.
#[test]
fn list_stated_and_unstated() -> TestResult {
    let kde = drop_down_look(&kde())?.list;
    assert!(kde.field_wide);
    assert_eq!(kde.max_rows, Some(10));
    let gnome = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let look = drop_down_look(&gnome)?;
    let list_look = &look.list;
    assert!(!list_look.field_wide);
    assert_eq!(list_look.max_rows, None);
    let menu_item = gnome.menu.item(WidgetState::HOVER);
    let row = RowLook::of(
        &menu_item,
        "menu.item(HOVER)",
        Some(&gnome.menu.item_label(WidgetState::HOVER)),
    )?;
    assert_eq!(list_look.rows.get(1), Some(&row));
    let mut all = options(12);
    all.push("A row much wider than the field it opens from".to_owned());
    let picked = Picked::default();
    let mut window = Window::new(
        framed(drop_down(&gnome, &all, None, &picked)?.width(120.0), None),
        SIZE,
    )?;
    let at = field(&window).ok_or("no field")?;
    let _ = press(&mut window, at.center());
    let (panel, _) = list(&mut window).ok_or("no list")?;
    let size = match list_look.text_size {
        Some(size) => size,
        None => window.renderer.default_size().0,
    };
    let rows = 13.0 * look.row_height(size) + list_look.padding.top + list_look.padding.bottom;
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

/// Focused, Space, Enter and Down open the list; Down, Up, End, Home and a
/// letter move its current row, a held key's repeats not; Enter takes it,
/// sends it once and closes; Escape closes and sends nothing.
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
    for opener in [key::Named::Space, key::Named::Enter, key::Named::ArrowDown] {
        assert!(named(&mut window, opener), "{opener:?} captured");
        assert!(open(&window), "{opener:?} opens");
        assert!(named(&mut window, key::Named::Escape));
        assert!(!open(&window), "Escape closes");
    }
    assert!(
        picked.borrow().is_empty(),
        "Escape sent {:?}",
        picked.borrow()
    );
    let _ = named(&mut window, key::Named::Space);
    let _ = named(&mut window, key::Named::ArrowDown);
    assert_eq!(current(&window), Some(0));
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
    assert!(named(&mut window, key::Named::Enter));
    assert!(!open(&window), "Enter closes");
    assert_eq!(*picked.borrow(), ["Blueberry"]);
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

/// The field's look by state reads `combo_box.field`, `label` and
/// `chevron` at the query of the state; its shadow shows at rest and
/// hovered and not while the list is open (D31). A focus taken by a key is
/// `FOCUS_VISIBLE`, by the pointer not.
#[test]
fn field_states() -> TestResult {
    let r = kde();
    let look = drop_down_look(&r)?;
    for (open, open_flag) in [(false, WidgetState::NONE), (true, WidgetState::OPEN)] {
        for (p, pointer) in POINTER.into_iter().enumerate() {
            for (f, focus) in FOCUS.into_iter().enumerate() {
                let q = open_flag | pointer | focus;
                let want = FieldLook {
                    field: Look::of(&r.combo_box.field(q), "combo_box.field", None)?,
                    label: text_color_of(&r.combo_box.label(q)),
                    arrow: MarkPaint::of(&r.combo_box.chevron(q)),
                };
                assert_eq!(look.field(true, open, p, f, None), Some(want), "{q:?}");
            }
        }
    }
    let all = options(4);
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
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
    Ok(())
}

/// `on_open` is sent when the list opens, `on_close` when it closes, here
/// by Escape in the list, told at the drop-down's next event.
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
    let _ = named(&mut window, key::Named::Escape);
    let closed = window.redraw_at(iced_core::time::Instant::now());
    assert_eq!(closed.published, 1, "on_close");
    let again = window.redraw_at(iced_core::time::Instant::now());
    assert_eq!(again.published, 0, "told twice");
    Ok(())
}

/// The arrow is `marks.arrow` written at `combo_box.chevron`'s size,
/// centred in the arrow's column at the field's end, in the chevron's
/// colour: its darkest pixel in the column is that colour, and the label's
/// room before the column holds none of it where nothing is chosen.
#[test]
fn the_arrow_is_drawn_in_its_column() -> TestResult {
    let r = kde();
    let look = drop_down_look(&r)?;
    assert!(look.arrow.is_some(), "kde-breeze's arrow is not written");
    let all = options(4);
    let picked = Picked::default();
    let mut window = Window::new(framed(drop_down(&r, &all, None, &picked)?, None), SIZE)?;
    let at = field(&window).ok_or("no field")?;
    let size = look.text_size.ok_or("no size")?;
    let width = look.column(size);
    let column_x = at.x + at.width - look.padding.right - width;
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
