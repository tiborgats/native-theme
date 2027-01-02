use iced_aw::date_picker::Date;
use iced_core::widget::operation::Outcome;
use iced_core::{clipboard, mouse};
use native_theme::Preset;

use super::*;
use crate::widgets::drop_down::tests::SIZE;
use crate::widgets::mirrored::theme;
use crate::widgets::text_field::tests::{TestResult, renderer};

mod fading;

const DATE: Date = Date::from_ymd(2026, 12, 15);

/// A window holding a date picker whose calendar is open, at a scale.
struct Open {
    element: Element<'static, Option<Date>, Theme, Renderer>,
    tree: Tree,
    node: layout::Node,
    renderer: Renderer,
}

impl Open {
    fn new(direction: Direction, scale: f32) -> Result<Self, String> {
        Self::of(Preset::KdeBreeze, direction, scale)
    }

    fn of(preset: Preset, direction: Direction, scale: f32) -> Result<Self, String> {
        let r = theme(preset, direction);
        let picker = DatePicker::new(true, DATE, iced_widget::text("Date"), None, Some);
        let mut element = crate::widgets::window_scale(Some(scale), date_picker(&r, picker));
        let renderer = renderer()?;
        let mut tree = Tree::new(&element);
        let node = element.as_widget_mut().layout(
            &mut tree,
            &renderer,
            &layout::Limits::new(Size::ZERO, SIZE),
        );
        Ok(Self {
            element,
            tree,
            node,
            renderer,
        })
    }

    /// The calendar's layout, as the window lays its overlay.
    fn calendar(&mut self) -> Result<layout::Node, String> {
        let Self {
            element,
            tree,
            node,
            renderer,
        } = self;
        let mut overlay = element
            .as_widget_mut()
            .overlay(
                tree,
                Layout::new(node),
                renderer,
                &Rectangle::with_size(SIZE),
                Vector::ZERO,
            )
            .ok_or("no overlay")?;
        Ok(overlay.as_overlay_mut().layout(renderer, SIZE))
    }

    /// The texts the calendar shows and where, as its operation reports
    /// them, the calendar drawn first.
    fn texts(&mut self) -> Result<Vec<(Rectangle, String)>, String> {
        let laid = self.calendar()?;
        let Self {
            element,
            tree,
            node,
            renderer,
        } = self;
        let mut overlay = element
            .as_widget_mut()
            .overlay(
                tree,
                Layout::new(node),
                renderer,
                &Rectangle::with_size(SIZE),
                Vector::ZERO,
            )
            .ok_or("no overlay")?;
        overlay.as_overlay().draw(
            renderer,
            &Theme::Light,
            &renderer::Style {
                text_color: iced_core::Color::BLACK,
            },
            Layout::new(&laid),
            mouse::Cursor::Unavailable,
        );
        let mut texts = Texts(Vec::new());
        overlay
            .as_overlay_mut()
            .operate(Layout::new(&laid), renderer, &mut texts);
        Ok(texts.0)
    }

    /// A click of the left button at `at`, and what the calendar published.
    fn click(&mut self, at: Point) -> Result<Vec<Option<Date>>, String> {
        self.send(
            &[
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            at,
        )
    }

    /// `events` with the pointer at `at`, in one batch as a window sends
    /// them: the calendar made once, and made again after an event that
    /// leaves the layout invalid, the window laid again first (iced_runtime
    /// 0.14.0 `UserInterface::update`); and what the calendar published.
    fn send(&mut self, events: &[Event], at: Point) -> Result<Vec<Option<Date>>, String> {
        let mut messages = Vec::new();
        let mut events = events.iter();
        loop {
            let laid = self.calendar()?;
            let Self {
                element,
                tree,
                node,
                renderer,
            } = self;
            let mut invalid = false;
            {
                let mut overlay = element
                    .as_widget_mut()
                    .overlay(
                        tree,
                        Layout::new(node),
                        renderer,
                        &Rectangle::with_size(SIZE),
                        Vector::ZERO,
                    )
                    .ok_or("no overlay")?;
                for event in events.by_ref() {
                    let mut shell = Shell::new(&mut messages);
                    overlay.as_overlay_mut().update(
                        event,
                        Layout::new(&laid),
                        mouse::Cursor::Available(at),
                        renderer,
                        &mut clipboard::Null,
                        &mut shell,
                    );
                    if shell.is_layout_invalid() {
                        invalid = true;
                        break;
                    }
                }
            }
            if !invalid {
                return Ok(messages);
            }
            *node = element.as_widget_mut().layout(
                tree,
                renderer,
                &layout::Limits::new(Size::ZERO, SIZE),
            );
        }
    }
}

/// The texts an operation meets, with their bounds.
struct Texts(Vec<(Rectangle, String)>);

impl Operation for Texts {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text(&mut self, _id: Option<&iced_core::widget::Id>, bounds: Rectangle, text: &str) {
        self.0.push((bounds, text.to_owned()));
    }

    fn finish(&self) -> Outcome<()> {
        Outcome::None
    }
}

/// Every node of `layout` after its first, in order, its bounds from the
/// first's corner.
fn parts(layout: Layout<'_>, root: Point, into: &mut Vec<Rectangle>) {
    for child in layout.children() {
        let bounds = child.bounds();
        into.push(Rectangle {
            x: bounds.x - root.x,
            y: bounds.y - root.y,
            ..bounds
        });
        parts(child, root, into);
    }
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// From right to left the calendar is its left-to-right self mirrored, as
/// KDE's date picker at 1, 1.25, 1.5 and 2 (kde-more.md K327, K357: every
/// part at x' = W − x − w): each part as wide and high, at the same y, as
/// far from the right edge as from the left left to right; the arrows keep
/// their pictures, ◀ drawn at each row's left end and ▶ at its right, and
/// change places with their meaning (K235): the ◀ at the left end of the
/// month's row goes to the next month, from left to right to the previous.
#[test]
fn from_right_to_left_the_calendar_is_mirrored_as_kdes() -> TestResult {
    for scale in [1.0_f32, 1.25, 1.5, 2.0] {
        let mut ltr = Open::new(Direction::Ltr, scale)?;
        let mut rtl = Open::new(Direction::Rtl, scale)?;
        let (left, right) = (ltr.calendar()?, rtl.calendar()?);
        let (a, b) = (left.bounds(), right.bounds());
        assert_eq!(a, b, "at {scale}: the calendar's place");
        let (mut ltr_parts, mut rtl_parts) = (Vec::new(), Vec::new());
        parts(Layout::new(&left), a.position(), &mut ltr_parts);
        parts(Layout::new(&right), b.position(), &mut rtl_parts);
        assert_eq!(ltr_parts.len(), rtl_parts.len(), "at {scale}");
        assert!(
            ltr_parts.len() > 50,
            "at {scale}: {} parts",
            ltr_parts.len()
        );
        for (i, (l, r)) in ltr_parts.iter().zip(&rtl_parts).enumerate() {
            assert!(
                near(r.x, a.width - l.x - l.width)
                    && near(r.y, l.y)
                    && near(r.width, l.width)
                    && near(r.height, l.height),
                "at {scale}, part {i}: {r:?}, not {l:?} mirrored"
            );
        }
        for (open, next) in [(&mut ltr, false), (&mut rtl, true)] {
            let texts = open.texts()?;
            let what = format!("{} at {scale}", if next { "rtl" } else { "ltr" });
            // The month's row, then the year's: an arrow, the name, an arrow.
            let [first, _, last, year_first, _, year_last] = [0, 1, 2, 3, 4, 5]
                .map(|i| texts.get(i).map(|(bounds, _)| *bounds).unwrap_or_default());
            assert!(first.x < last.x, "{what}: ◀ at the month's left end");
            assert!(
                year_first.x < year_last.x,
                "{what}: ◀ at the year's left end"
            );
            open.click(first.center())?;
            let ok = open
                .calendar()?
                .children()
                .get(2)
                .map(layout::Node::bounds)
                .ok_or("no OK button")?;
            let ok = Rectangle {
                x: ok.x + a.x,
                y: ok.y + a.y,
                ..ok
            };
            let published = open.click(ok.center())?;
            let date = published
                .first()
                .copied()
                .flatten()
                .ok_or(format!("{what}: no date chosen"))?;
            let (year, month) = if next { (2027, 1) } else { (2026, 11) };
            assert_eq!(
                (date.year, date.month, date.day),
                (year, month, 15),
                "{what}: the ◀ at the left end"
            );
        }
    }
    Ok(())
}

/// The press of `key` at `location`.
fn press(key: keyboard::Key, location: keyboard::Location) -> Event {
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: key.clone(),
        modified_key: key,
        physical_key: keyboard::key::Physical::Unidentified(
            keyboard::key::NativeCode::Unidentified,
        ),
        location,
        modifiers: keyboard::Modifiers::empty(),
        text: None,
        repeat: false,
    })
}

fn typed(text: &str) -> Event {
    press(
        keyboard::Key::Character(text.into()),
        keyboard::Location::Standard,
    )
}

fn named(key: keyboard::key::Named) -> Event {
    press(keyboard::Key::Named(key), keyboard::Location::Standard)
}

/// The calendar's parts of `open`, and its month's ▶.
fn parts_of(open: &mut Open) -> Result<(Parts, Rectangle), String> {
    let laid = open.calendar()?;
    let layout = Layout::new(&laid);
    let parts = Parts::of(layout).ok_or("no calendar")?;
    let next = (layout.children().next())
        .and_then(|column| column.children().next())
        .and_then(|rows| rows.children().next())
        .and_then(|month| month.children().nth(2))
        .ok_or("no month's ▶")?
        .bounds();
    Ok((parts, next))
}

fn ymd(published: &[Option<Date>]) -> Option<(i32, u32, u32)> {
    let date = published.first().copied().flatten()?;
    Some((date.year, date.month, date.day))
}

/// Under kde-breeze's `KDatePicker` the day table with the focus takes
/// KDE's keys (K925): Plus is the day after and Minus the day before, the
/// keypad's too, Page Up, Page Down, Home and End do nothing, Return and
/// the keypad's Enter report the date chosen, N goes to today; without the
/// focus on the table none of them does anything (K235's popup). At the
/// release of a press on the month's ▶ the focus is on the day table
/// (K330), so Plus then moves the day; while it is held, the focus stays on
/// the table where it was there and off it where it was on the year's row.
/// Under adwaita, which states no
/// `calendar.interaction`, `iced_aw`'s own: none of them.
#[test]
fn kdes_day_table_takes_its_keys() -> TestResult {
    use keyboard::key::Named;
    let mut open = Open::new(Direction::Ltr, 1.0)?;
    let (parts, next) = parts_of(&mut open)?;
    let away = parts.submit.center();
    let keys = [typed("+"), named(Named::Enter)];
    assert!(open.send(&keys, away)?.is_empty(), "no focus on the table");
    let over = Event::Mouse(mouse::Event::CursorMoved {
        position: parts.names.center(),
    });
    open.send(std::slice::from_ref(&over), parts.names.center())?;
    let numpad = keyboard::Location::Numpad;
    let keys = [
        typed("+"),
        typed("-"),
        press(keyboard::Key::Character("-".into()), numpad),
        named(Named::PageUp),
        named(Named::PageDown),
        named(Named::Home),
        named(Named::End),
        press(keyboard::Key::Named(Named::Enter), numpad),
    ];
    assert_eq!(ymd(&open.send(&keys, away)?), Some((2026, 12, 14)));
    let today = Date::today();
    let keys = [typed("n"), named(Named::Enter)];
    assert_eq!(
        ymd(&open.send(&keys, away)?),
        Some((today.year, today.month, today.day)),
        "N: today"
    );
    // N and a key after it in one batch: the key acts on today, as it
    // does in the next batch.
    let mut after_n = Vec::new();
    for batches in [
        vec![vec![typed("n"), typed("+"), named(Named::Enter)]],
        vec![vec![typed("n")], vec![typed("+"), named(Named::Enter)]],
    ] {
        let mut open = Open::new(Direction::Ltr, 1.0)?;
        open.send(std::slice::from_ref(&over), parts.names.center())?;
        let mut published = Vec::new();
        for batch in batches {
            published.extend(open.send(&batch, away)?);
        }
        after_n.push(ymd(&published));
    }
    assert!(after_n.iter().all(Option::is_some), "{after_n:?}");
    assert_eq!(
        after_n.first(),
        after_n.get(1),
        "N, then + in the same batch"
    );

    let mut open = Open::new(Direction::Rtl, 1.0)?;
    let (rtl, _) = parts_of(&mut open)?;
    let at = rtl.names.center();
    open.send(
        &[Event::Mouse(mouse::Event::CursorMoved { position: at })],
        at,
    )?;
    let keys = [typed("+"), named(Named::ArrowRight), named(Named::Enter)];
    assert_eq!(
        ymd(&open.send(&keys, rtl.submit.center())?),
        Some((2026, 12, 17)),
        "from right to left as from left to right (K235)"
    );

    let mut open = Open::new(Direction::Ltr, 1.0)?;
    open.click(next.center())?;
    let keys = [typed("+"), named(Named::Enter)];
    assert_eq!(
        ymd(&open.send(&keys, away)?),
        Some((2027, 1, 16)),
        "the month's ▶: the focus on the table"
    );
    // The press alone, the focus on the table before it: still there
    // (K330), not on the month's row.
    let mut open = Open::new(Direction::Ltr, 1.0)?;
    open.send(std::slice::from_ref(&over), parts.names.center())?;
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    open.send(std::slice::from_ref(&press), next.center())?;
    assert_eq!(
        ymd(&open.send(&keys, next.center())?),
        Some((2027, 1, 16)),
        "the month's ▶ held: the focus on the table"
    );
    // The press alone, the focus on the year's row before it: not on the
    // table, which a press on an arrow gives no focus (K330).
    let mut open = Open::new(Direction::Ltr, 1.0)?;
    open.click(parts.year.center())?;
    open.send(&[press], next.center())?;
    assert!(
        open.send(&keys, next.center())?.is_empty(),
        "the month's ▶ held from the year's row: not on the table"
    );

    let adwaita = theme(Preset::Adwaita, Direction::Ltr);
    assert_eq!(adwaita.calendar.interaction, None);
    let mut open = Open::of(Preset::Adwaita, Direction::Ltr, 1.0)?;
    let (parts, _) = parts_of(&mut open)?;
    open.send(&[over], parts.names.center())?;
    let keys = [typed("+"), typed("n"), named(Named::Enter)];
    assert!(
        open.send(&keys, parts.submit.center())?.is_empty(),
        "adwaita"
    );
    Ok(())
}
