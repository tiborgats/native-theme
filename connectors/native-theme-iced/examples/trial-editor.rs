//! The long-text trial (the iced part's O4): the connector's `TextArea`,
//! whose highlighter colours every line it is handed, beside iced's own
//! `text_editor`, in a text of 5,000 lines under kde-breeze light.
//!
//! - `drag`: a press near the area's top, then the pointer moved down with
//!   the button held over 120 frames, past the area's bottom, so the
//!   selection grows; each frame the layout, the events with the redraw
//!   request, and the drawing read back (`Headless::screenshot`), timed
//!   apart. `move`: the same without the press. Each editor twice, iced's
//!   first, so that neither carries the renderer's first frames alone; then
//!   all of it again with the text first scrolled down near its end
//!   ([`DEEP`]).
//! - `ime`: the area focused, the input method's `Opened` and a `Preedit`,
//!   a redraw request (where the area hands its editor `Focused`, the
//!   preedit asked of the input method then read), then a `Commit`: the
//!   text inserted.
//!
//! Each runs on `wgpu` and `tiny-skia`, as `Headless::new` makes them.
//!
//! ```text
//! cargo run --release -p native-theme-iced --example trial-editor
//! ```

use std::error::Error;
use std::time::{Duration, Instant};

use iced::advanced::input_method::{self, InputMethod};
use iced::advanced::layout;
use iced::advanced::renderer::{self, Headless};
use iced::advanced::widget::{self, Tree, operation::focusable};
use iced::advanced::{Layout, Shell, clipboard};
use iced::widget::text_editor::{Action, Content};
use iced::{Color, Element, Event, Font, Length, Pixels, Point, Rectangle, Size, Theme};
use iced::{mouse, window};
use native_theme::{Preset, ThemeContext};
use native_theme_iced::widgets::TextArea;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// The renderers iced_test's `ICED_TEST_BACKEND` names.
const BACKENDS: [&str; 2] = ["wgpu", "tiny-skia"];

/// The window, in logical pixels.
const WINDOW: Size = Size::new(420.0, 320.0);

/// The text's lines and the drag's frames.
const LINES: usize = 5_000;
const FRAMES: usize = 120;

const ID: &str = "area";

/// Which editor a run shows.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Ours,
    Iceds,
}

/// The editor of `kind` over `content`.
fn editor<'a>(
    kind: Kind,
    r: &native_theme::ResolvedTheme,
    content: &'a Content,
) -> Result<Element<'a, Action, Theme, iced::Renderer>> {
    Ok(match kind {
        Kind::Ours => TextArea::new(r, content)?
            .on_action(|action| action)
            .id(ID)
            .size(14.0)
            .width(400.0)
            .height(Length::Fixed(300.0))
            .into(),
        Kind::Iceds => iced::widget::text_editor(content)
            .on_action(|action| action)
            .id(ID)
            .size(14.0)
            .width(400.0)
            .height(Length::Fixed(300.0))
            .into(),
    })
}

/// A frame: `events`, then a redraw request, handed to `element` laid out in
/// `node`; the actions it sent and the preedit the shell asked the input
/// method to show at the redraw request.
fn hand(
    element: &mut Element<'_, Action, Theme, iced::Renderer>,
    tree: &mut Tree,
    node: &layout::Node,
    renderer: &iced::Renderer,
    events: &[Event],
    cursor: mouse::Cursor,
) -> (Vec<Action>, Option<String>) {
    let mut actions = Vec::new();
    let mut preedit = None;
    let viewport = Rectangle::with_size(WINDOW);
    let redraw = Event::Window(window::Event::RedrawRequested(Instant::now()));
    for event in events.iter().chain([&redraw]) {
        let mut shell = Shell::new(&mut actions);
        element.as_widget_mut().update(
            tree,
            event,
            Layout::new(node),
            cursor,
            renderer,
            &mut clipboard::Null,
            &mut shell,
            &viewport,
        );
        if matches!(event, Event::Window(window::Event::RedrawRequested(_)))
            && let InputMethod::Enabled {
                preedit: Some(shown),
                ..
            } = shell.input_method()
        {
            preedit = Some(shown.content.clone());
        }
    }
    (actions, preedit)
}

/// `element` laid out in the window, its state `tree` diffed to it.
fn laid(
    element: &mut Element<'_, Action, Theme, iced::Renderer>,
    tree: &mut Tree,
    renderer: &iced::Renderer,
) -> layout::Node {
    tree.diff(element.as_widget());
    element
        .as_widget_mut()
        .layout(tree, renderer, &layout::Limits::new(Size::ZERO, WINDOW))
}

/// `element` drawn and read back.
fn drawn(
    element: &Element<'_, Action, Theme, iced::Renderer>,
    tree: &Tree,
    node: &layout::Node,
    renderer: &mut iced::Renderer,
    theme: &Theme,
    cursor: mouse::Cursor,
) -> Vec<u8> {
    use iced::advanced::Renderer as _;
    let viewport = Rectangle::with_size(WINDOW);
    renderer.reset(viewport);
    element.as_widget().draw(
        tree,
        renderer,
        theme,
        &renderer::Style {
            text_color: Color::BLACK,
        },
        Layout::new(node),
        cursor,
        &viewport,
    );
    let size = Size::new(WINDOW.width as u32, WINDOW.height as u32);
    renderer.screenshot(size, 1.0, Color::WHITE)
}

/// The median, the 95th percentile and the longest of `times`, in ms.
fn spread(times: &mut [Duration]) -> String {
    times.sort();
    let at = |q: f64| times.get(((times.len() as f64 - 1.0) * q).round() as usize);
    let ms = |d: Option<&Duration>| match d {
        Some(d) => format!("{:7.2}", d.as_secs_f64() * 1000.0),
        None => "   none".to_owned(),
    };
    format!(
        "median {}  p95 {}  max {}",
        ms(at(0.5)),
        ms(at(0.95)),
        ms(times.last())
    )
}

fn text() -> String {
    (0..LINES)
        .map(|i| format!("Line {i}: the quick brown fox jumps over the lazy dog, again and again."))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The line the `deep` runs scroll the text to before the drag (review 61
/// S4: near the text's end, where a highlighter laying every line again
/// from the first pays for each line above the view).
const DEEP: usize = 4_900;

/// The rows each of [`text`]'s lines is laid in, at the trial's width: a
/// scroll of 4,900 rows ended the drag on line 2,458, 2,450 below the
/// unscrolled drag's line 8 (round 62's first run).
const ROWS_PER_LINE: usize = 2;

/// The drag over `FRAMES` frames in the editor of `kind`, the button held
/// (`press`) or the pointer moved alone; with `deep`, the text first
/// scrolled down to line [`DEEP`].
fn run_drag(
    backend: &str,
    (kind, press, deep): (Kind, bool, bool),
    renderer: &mut iced::Renderer,
    r: &native_theme::ResolvedTheme,
    theme: &Theme,
) -> Result<()> {
    let mut content = Content::with_text(&text());
    if deep {
        // Laid out once first, so that the editor scrolls by its lines'
        // height, not the one an unlaid buffer holds.
        {
            let mut element = editor(kind, r, &content)?;
            let mut tree = Tree::new(element.as_widget());
            let _ = laid(&mut element, &mut tree, renderer);
        }
        content.perform(Action::Scroll {
            lines: i32::try_from(DEEP * ROWS_PER_LINE)?,
        });
    }
    let mut kept: Option<Tree> = None;
    let (mut laying, mut handling, mut drawing) = (Vec::new(), Vec::new(), Vec::new());
    for frame in 0..=FRAMES {
        let mut element = editor(kind, r, &content)?;
        let tree = kept.get_or_insert_with(|| Tree::new(element.as_widget()));
        let started = Instant::now();
        let node = laid(&mut element, tree, renderer);
        let after_layout = Instant::now();
        let y = 20.0 + (WINDOW.height + 60.0) * frame as f32 / FRAMES as f32;
        let point = Point::new(150.0, y);
        let cursor = mouse::Cursor::Available(point);
        let moved = Event::Mouse(mouse::Event::CursorMoved { position: point });
        let events = if frame == 0 && press {
            vec![
                moved,
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            ]
        } else {
            vec![moved]
        };
        let (actions, _) = hand(&mut element, tree, &node, renderer, &events, cursor);
        let after_events = Instant::now();
        let _ = drawn(&element, tree, &node, renderer, theme, cursor);
        let after_draw = Instant::now();
        drop(element);
        for action in actions {
            content.perform(action);
        }
        if frame > 0 {
            laying.push(after_layout - started);
            handling.push(after_events - after_layout);
            drawing.push(after_draw - after_events);
        }
    }
    let selected = content.selection().map(|s| s.lines().count());
    let what = if press { "drag" } else { "move" };
    let at = if deep {
        format!(" from line {DEEP}")
    } else {
        String::new()
    };
    let cursor = content.cursor().position.line;
    println!(
        "{backend:9} {kind:?} {what}{at}, {FRAMES} frames, lines selected at the end: {selected:?}, \
         the cursor on line {cursor}"
    );
    println!("  layout          {}", spread(&mut laying));
    println!("  events, redraw  {}", spread(&mut handling));
    println!("  draw, read back {}", spread(&mut drawing));
    Ok(())
}

/// The input method's events in the focused editor of `kind`.
fn run_ime(
    backend: &str,
    kind: Kind,
    renderer: &mut iced::Renderer,
    r: &native_theme::ResolvedTheme,
) -> Result<()> {
    let mut content = Content::with_text("abc");
    let mut element = editor(kind, r, &content)?;
    let mut tree = Tree::new(element.as_widget());
    let node = laid(&mut element, &mut tree, renderer);
    element.as_widget_mut().operate(
        &mut tree,
        Layout::new(&node),
        renderer,
        &mut focusable::focus(widget::Id::new(ID)),
    );
    let none = mouse::Cursor::Unavailable;
    let preedit = "か".to_owned();
    let events = [
        Event::InputMethod(input_method::Event::Opened),
        Event::InputMethod(input_method::Event::Preedit(
            preedit.clone(),
            Some(0..preedit.len()),
        )),
    ];
    let (first, shown) = hand(&mut element, &mut tree, &node, renderer, &events, none);
    let commit = [Event::InputMethod(input_method::Event::Commit(
        preedit.clone(),
    ))];
    let (second, still) = hand(&mut element, &mut tree, &node, renderer, &commit, none);
    drop(element);
    for action in first.into_iter().chain(second) {
        content.perform(action);
    }
    println!(
        "{backend:9} {kind:?} ime: preedit asked at the redraw {shown:?}, after the commit {still:?}, text {:?}",
        content.text()
    );
    Ok(())
}

fn main() -> Result<()> {
    let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let theme = Theme::Light;
    for backend in BACKENDS {
        let made = <iced::Renderer as Headless>::new(Font::DEFAULT, Pixels(14.0), Some(backend));
        let Some(mut renderer) = iced::futures::executor::block_on(made) else {
            println!("{backend}: no renderer");
            continue;
        };
        println!("{backend}: {}", renderer.name());
        for deep in [false, true] {
            for press in [true, false] {
                for kind in [Kind::Iceds, Kind::Ours, Kind::Iceds, Kind::Ours] {
                    run_drag(backend, (kind, press, deep), &mut renderer, &r, &theme)?;
                }
            }
        }
        for kind in [Kind::Ours, Kind::Iceds] {
            run_ime(backend, kind, &mut renderer, &r)?;
        }
    }
    Ok(())
}
