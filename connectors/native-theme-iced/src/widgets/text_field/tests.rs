use iced::Font;
use iced::advanced::renderer::Headless;
use iced_core::time::Duration;
use iced_core::widget::operation::{focusable, text_input as text_operation};
use iced_core::{Renderer as _, clipboard};
use native_theme::{PartPatch, Preset, ThemeContext, ThemePatch};

use super::*;

mod keys;
mod typing;

pub(crate) type TestResult = Result<(), Box<dyn std::error::Error>>;
pub(crate) type El<'a> = Element<'a, (), Theme, iced::Renderer>;
type Paragraph = <iced::Renderer as text::Renderer>::Paragraph;

/// The renderer the pixels are read from: `ICED_TEST_BACKEND`'s
/// (`tiny-skia` or `wgpu`), tiny-skia where it names none.
pub(crate) fn renderer() -> Result<iced::Renderer, String> {
    let backend = std::env::var("ICED_TEST_BACKEND").unwrap_or_else(|_| "tiny-skia".to_owned());
    iced::futures::executor::block_on(<iced::Renderer as Headless>::new(
        Font::DEFAULT,
        Pixels(16.0),
        Some(&backend),
    ))
    .ok_or(format!("no {backend} renderer"))
}

pub(crate) fn kde() -> ResolvedTheme {
    native_theme::Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light())
}

/// The control `make` builds, focused by Tab under kde-breeze, then built
/// under adwaita without its buttons', fields' and slider's interactions for
/// one event, and under kde-breeze again: it holds no focus, as a theme that
/// gives it none clears it (as [`crate::widgets::Button`] does).
pub(crate) fn assert_no_interaction_clears_the_focus(
    what: &str,
    size: Size,
    make: impl Fn(&ResolvedTheme) -> Mapped<El<'static>>,
) -> TestResult {
    let mut adwaita = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    adwaita.button.interaction = None;
    adwaita.input.interaction = None;
    adwaita.slider.interaction = None;
    let mut window = Window::new(make(&kde())?, size)?;
    window.operate_chained(focusable::focus_next());
    assert!(window.holds_focus(), "{what}: precondition, Tab focuses it");
    window.rebuild(make(&adwaita)?);
    let _ = window.redraw_at(Instant::now());
    window.rebuild(make(&kde())?);
    assert!(!window.holds_focus(), "{what}: the focus kept");
    Ok(())
}

/// kde-breeze's line edit is ringed as `input.field`'s focus states (K948,
/// K949): the `QFocusFrame`'s band 2 wide from 1 inside the field, its inner
/// edge's corners 5, for a key's focus alone; a click's focus shows none.
#[test]
fn a_line_edit_is_ringed_for_a_keys_focus_alone() -> TestResult {
    let (ring, key) = TextField::<(), iced::Renderer>::new(&kde(), "", "")?.rings();
    let ring = ring.ok_or("a ring")?;
    assert_eq!(key, Some(ring));
    assert_eq!(ring.offset, -1.0);
    assert_eq!(ring.width, 2.0);
    assert!(ring.keyboard_only);
    assert_eq!(ring.corners, Some(iced_core::border::Radius::from(5.0)));
    Ok(())
}

/// A label `0` wide and high, filled with the text colour it is given: a
/// pixel of it is the colour the widget round it draws its label in.
pub(crate) struct Swatch(pub(crate) f32);

impl iced_core::Widget<(), Theme, iced::Renderer> for Swatch {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.0), Length::Fixed(self.0))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(Size::new(self.0, self.0))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        renderer.fill_quad(
            renderer::Quad {
                bounds: layout.bounds(),
                ..renderer::Quad::default()
            },
            style.text_color,
        );
    }
}

/// An element laid out on `size`, its tree, and the renderer it is drawn
/// on: the frame of a window holding it alone.
pub(crate) struct Window<'a> {
    pub(crate) element: El<'a>,
    pub(crate) tree: Tree,
    pub(crate) node: layout::Node,
    pub(crate) renderer: iced::Renderer,
    pub(crate) size: Size,
}

/// What a [`Window::event`] left in the shell.
pub(crate) struct Handled {
    pub(crate) layout_invalid: bool,
    pub(crate) input_method: InputMethodShown,
    /// How many messages the widget published.
    pub(crate) published: usize,
    /// Whether the widget captured the event.
    pub(crate) captured: bool,
    /// Whether the widget asked for a frame.
    pub(crate) redraw: bool,
    /// The frame the widget asked for, at once, at a time or none.
    pub(crate) asked: window::RedrawRequest,
}

/// Whether the shell asked for the input method.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum InputMethodShown {
    Enabled,
    Disabled,
}

impl<'a> Window<'a> {
    pub(crate) fn new(element: El<'a>, size: Size) -> Result<Self, String> {
        let renderer = renderer()?;
        let mut element = element;
        let mut tree = Tree::new(&element);
        let node = element.as_widget_mut().layout(
            &mut tree,
            &renderer,
            &layout::Limits::new(Size::ZERO, size),
        );
        Ok(Self {
            element,
            tree,
            node,
            renderer,
            size,
        })
    }

    pub(crate) fn relayout(&mut self) {
        self.node = self.element.as_widget_mut().layout(
            &mut self.tree,
            &self.renderer,
            &layout::Limits::new(Size::ZERO, self.size),
        );
    }

    /// `element` in place of the window's, its widgets' state kept as
    /// iced's runtime keeps it across a view: diffed, then laid out.
    pub(crate) fn rebuild(&mut self, element: El<'a>) {
        self.element = element;
        self.tree.diff(self.element.as_widget());
        self.relayout();
    }

    pub(crate) fn operate(&mut self, operation: &mut dyn Operation) {
        self.element.as_widget_mut().operate(
            &mut self.tree,
            Layout::new(&self.node),
            &self.renderer,
            operation,
        );
    }

    pub(crate) fn focus(&mut self, id: &'static str) {
        self.operate(&mut focusable::focus(widget::Id::new(id)));
    }

    /// `operation`, and each operation its `finish` chains to, as iced's
    /// runtime runs one (iced_test 0.14.0 `src/emulator.rs`): `focus_next`
    /// first counts the focusable widgets, then moves the focus.
    pub(crate) fn operate_chained(&mut self, operation: impl Operation + 'static) {
        let mut current: Box<dyn Operation> = Box::new(operation);
        loop {
            self.operate(current.as_mut());
            let widget::operation::Outcome::Chain(next) = current.finish() else {
                break;
            };
            current = next;
        }
    }

    /// Whether a widget that reports itself focusable holds the focus, with
    /// an id or without.
    pub(crate) fn holds_focus(&mut self) -> bool {
        struct Any(bool);
        impl Operation for Any {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn focusable(
                &mut self,
                _id: Option<&widget::Id>,
                _bounds: Rectangle,
                state: &mut dyn widget::operation::Focusable,
            ) {
                self.0 |= state.is_focused();
            }
        }
        let mut any = Any(false);
        self.operate(&mut any);
        any.0
    }

    /// The id of the focused widget, where one with an id is focused.
    pub(crate) fn focused(&mut self) -> Option<widget::Id> {
        let mut find = focusable::find_focused();
        self.operate(&mut widget::operation::black_box(&mut find));
        match widget::operation::Operation::finish(&find) {
            widget::operation::Outcome::Some(id) => Some(id),
            _ => None,
        }
    }

    pub(crate) fn event(&mut self, event: Event, cursor: mouse::Cursor) -> Handled {
        self.event_with(event, cursor, &mut clipboard::Null)
    }

    /// [`Self::event`] with `clipboard` as the window's clipboard.
    pub(crate) fn event_with(
        &mut self,
        event: Event,
        cursor: mouse::Cursor,
        clipboard: &mut dyn clipboard::Clipboard,
    ) -> Handled {
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        self.element.as_widget_mut().update(
            &mut self.tree,
            &event,
            Layout::new(&self.node),
            cursor,
            &self.renderer,
            clipboard,
            &mut shell,
            &Rectangle::with_size(self.size),
        );
        let layout_invalid = shell.is_layout_invalid();
        let input_method = if shell.input_method().is_enabled() {
            InputMethodShown::Enabled
        } else {
            InputMethodShown::Disabled
        };
        let captured = shell.is_event_captured();
        let asked = shell.redraw_request();
        let redraw = asked == window::RedrawRequest::NextFrame;
        Handled {
            redraw,
            asked,
            layout_invalid,
            input_method,
            published: messages.len(),
            captured,
        }
    }

    /// Two frames a minute apart, from now on: a press before them makes no
    /// double click with the next one (`rows::Current::double_candidate`).
    pub(crate) fn a_while_later(&mut self) {
        let now = Instant::now();
        let _ = self.redraw_at(now);
        let _ = self.redraw_at(now + Duration::from_secs(60));
    }

    pub(crate) fn redraw_at(&mut self, now: Instant) -> Handled {
        self.frame(now, mouse::Cursor::Unavailable)
    }

    /// The frame at `now` with the pointer at `cursor`.
    pub(crate) fn frame(&mut self, now: Instant, cursor: mouse::Cursor) -> Handled {
        self.event(Event::Window(window::Event::RedrawRequested(now)), cursor)
    }

    /// The window drawn at `scale` over white: red, green, blue, alpha by
    /// pixel.
    pub(crate) fn shot(&mut self, scale: f32) -> Vec<u8> {
        self.shot_under(scale, mouse::Cursor::Unavailable)
    }

    /// [`Self::shot`] with the pointer at `cursor`, which iced's runtime
    /// hands a draw as it handed the update before it.
    pub(crate) fn shot_under(&mut self, scale: f32, cursor: mouse::Cursor) -> Vec<u8> {
        let viewport = Rectangle::with_size(self.size);
        self.renderer.reset(viewport);
        self.element.as_widget().draw(
            &self.tree,
            &mut self.renderer,
            &Theme::Light,
            &renderer::Style {
                text_color: Color::BLACK,
            },
            Layout::new(&self.node),
            cursor,
            &viewport,
        );
        let physical = Size::new(
            (self.size.width * scale).round() as u32,
            (self.size.height * scale).round() as u32,
        );
        // iced_tiny_skia 0.14.1's `screenshot` draws only the damage
        // `Rectangle::with_size` of the physical size, which it takes as
        // logical: below scale 1 a corner of the window. A shot as many
        // physical pixels as the window has logical ones covers it all, cut
        // back to the window's.
        let full = Size::new(
            physical.width.max(self.size.width.ceil() as u32),
            physical.height.max(self.size.height.ceil() as u32),
        );
        let shot = self.renderer.screenshot(full, scale, Color::WHITE);
        if full == physical {
            return shot;
        }
        let (stride, width) = (full.width as usize * 4, physical.width as usize * 4);
        shot.chunks(stride)
            .take(physical.height as usize)
            .flat_map(|row| row.iter().take(width).copied())
            .collect()
    }

    /// The pixel at `(x, y)` physical of `shot`, red, green and blue.
    pub(crate) fn pixel(&self, shot: &[u8], scale: f32, x: u32, y: u32) -> Option<[u8; 3]> {
        let width = (self.size.width * scale).round() as usize;
        let at = (y as usize * width + x as usize) * 4;
        let rgb = shot.get(at..at + 3)?;
        Some([rgb[0], rgb[1], rgb[2]])
    }

    /// The contents of the window's frame at `scale` which iced's wgpu
    /// renderer cuts to another layer's clip than their own
    /// ([`crate::widgets::merged_layers`]).
    pub(crate) fn moved_clips(
        &mut self,
        scale: f32,
    ) -> Result<Vec<(Rectangle, Rectangle)>, String> {
        self.moved_clips_under(scale, mouse::Cursor::Unavailable)
    }

    /// [`Self::moved_clips`] with the pointer at `cursor`.
    pub(crate) fn moved_clips_under(
        &mut self,
        scale: f32,
        cursor: mouse::Cursor,
    ) -> Result<Vec<(Rectangle, Rectangle)>, String> {
        self.renderer = crate::widgets::merged_layers::software()?;
        self.relayout();
        let _ = self.shot_under(scale, cursor);
        crate::widgets::merged_layers::moved_clips(&mut self.renderer, self.size)
    }

    /// The clips of the layers of the window's frame at `scale` that hold
    /// nothing ([`crate::widgets::merged_layers::empty_clips`]).
    pub(crate) fn empty_clips(&mut self, scale: f32) -> Result<Vec<Rectangle>, String> {
        self.renderer = crate::widgets::merged_layers::software()?;
        self.relayout();
        let _ = self.shot(scale);
        crate::widgets::merged_layers::empty_clips(&mut self.renderer)
    }
}

/// A window whose frames are taken at set times, to follow a fade.
pub(crate) struct Timed<'a> {
    pub(crate) window: Window<'a>,
    start: Instant,
    shot: Vec<u8>,
    /// Whether the last frame asked for another.
    pub(crate) redraw: bool,
    /// The frame the last one asked for, at once, at a time or none.
    pub(crate) asked: window::RedrawRequest,
}

impl<'a> Timed<'a> {
    /// `element` at rest, the pointer away, its first frame 1 s before the
    /// times [`Self::at`] counts.
    pub(crate) fn new(element: El<'a>, size: Size) -> Result<Self, String> {
        let start = Instant::now() + Duration::from_secs(1);
        let mut window = Window::new(element, size)?;
        let _ = window.redraw_at(start - Duration::from_secs(1));
        Ok(Self {
            window,
            start,
            shot: Vec::new(),
            redraw: false,
            asked: window::RedrawRequest::Wait,
        })
    }

    /// The frame `ms` ms in with the pointer at `cursor`, drawn at scale 1.
    pub(crate) fn at(&mut self, ms: u64, cursor: mouse::Cursor) -> &Self {
        let handled = self
            .window
            .frame(self.start + Duration::from_millis(ms), cursor);
        self.redraw = handled.redraw;
        self.asked = handled.asked;
        self.shot = self.window.shot_under(1.0, cursor);
        self
    }

    /// The pixel at `(x, y)` in the last frame; white outside it.
    pub(crate) fn px(&self, (x, y): (u32, u32)) -> [u8; 3] {
        self.window
            .pixel(&self.shot, 1.0, x, y)
            .unwrap_or([u8::MAX; 3])
    }
}

/// Asserts that `got` is `part` of the way from `a` to `b`, within two steps
/// a channel.
#[track_caller]
pub(crate) fn assert_between(got: [u8; 3], a: [u8; 3], b: [u8; 3], part: f32, what: &str) {
    for ((got, a), b) in got.into_iter().zip(a).zip(b) {
        let want = f32::from(a) + (f32::from(b) - f32::from(a)) * part;
        assert!(
            (f32::from(got) - want).abs() <= 2.0,
            "{what}: {got}, expected {want} ({part} from {a} to {b})"
        );
    }
}

/// kde-breeze with a field's line, set by `part`, red under the pointer and
/// blue with the focus.
pub(crate) fn lined(
    part: impl Fn(ThemePatch, WidgetState, PartPatch) -> ThemePatch,
) -> ResolvedTheme {
    let line = |r, g, b| {
        PartPatch::new().stroke(native_theme::Stroke::uniform_aligned(
            1.0,
            native_theme::Color::rgb(r, g, b),
            native_theme::StrokeAlign::Center,
        ))
    };
    let patch = part(ThemePatch::new(), WidgetState::HOVER, line(1.0, 0.0, 0.0));
    let patch = part(patch, WidgetState::FOCUSED, line(0.0, 0.0, 1.0));
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light())
}

/// `preset` with the part `of` patches filled white, and red in `state`, its
/// transition 100 ms, evenly.
pub(crate) fn reddened(
    preset: Preset,
    state: WidgetState,
    of: impl Fn(ThemePatch, WidgetState, PartPatch) -> ThemePatch,
) -> ResolvedTheme {
    let part = |g, b| {
        PartPatch::new()
            .fill(native_theme::Paint::Solid(native_theme::Color::rgb(
                1.0, g, b,
            )))
            .transition(Some(native_theme::Transition {
                duration_ms: 100,
                delay_ms: 0,
                timing: native_theme::Timing::Linear,
            }))
    };
    let patch = of(ThemePatch::new(), WidgetState::NONE, part(1.0, 1.0));
    let patch = of(patch, state, part(0.0, 0.0));
    native_theme::Theme::preset(preset)
        .with_patch(patch)
        .resolve(&ThemeContext::light())
}

/// K194: a field's line fades both ways under the pointer, and gaining or
/// losing the focus it mixes the line of that moment without the focus, the
/// hovered or the resting one, with the focused: `field`, its line red
/// under the pointer and blue with the focus ([`lined`]), the point `line`
/// on that line and `over` inside it, the id [`widget::Id`] `id`.
pub(crate) fn assert_focus_fades_from_the_hovered_line(
    field: El<'_>,
    size: Size,
    line: (u32, u32),
    over: Point,
    id: &'static str,
) -> TestResult {
    let (red, blue) = ([255, 0, 0], [0, 0, 255]);
    let none = mouse::Cursor::Unavailable;
    let over = mouse::Cursor::Available(over);
    let mut t = Timed::new(field, size)?;
    let rest = t.at(0, none).px(line);
    assert!(!t.redraw, "at rest");
    assert_eq!(t.at(0, over).px(line), rest, "the pointer just on it");
    assert!(t.redraw);
    assert_between(t.at(50, over).px(line), rest, red, 0.5, "50 ms under it");
    assert_between(t.at(100, over).px(line), rest, red, 1.0, "hovered");
    assert!(!t.redraw, "hovered and settled");

    t.window.focus(id);
    assert_between(t.at(200, over).px(line), red, blue, 0.0, "focused");
    assert_between(t.at(250, over).px(line), red, blue, 0.5, "50 ms on");
    // The pointer leaves: the fade goes on from the resting line.
    assert_between(t.at(265, none).px(line), rest, blue, 0.6, "left");
    assert_between(t.at(300, none).px(line), rest, blue, 1.0, "settled");

    // The pointer on a focused field shows nothing; the focus then leaves
    // towards the hovered line.
    assert_between(t.at(400, over).px(line), rest, blue, 1.0, "hovered");
    t.window.operate(&mut focusable::unfocus::<()>());
    let _ = t.at(500, over);
    assert_between(t.at(550, over).px(line), blue, red, 0.5, "unfocused");
    assert_between(t.at(600, over).px(line), blue, red, 1.0, "back");
    Ok(())
}

#[test]
fn the_focus_fade_starts_from_the_hovered_line() -> TestResult {
    let r = lined(|patch, state, part| {
        patch.input(native_theme::InputRule::new().states(state).field(part))
    });
    let field = ours(&r, "text", |field| field)?;
    assert_focus_fades_from_the_hovered_line(field, SIZE, (0, 10), Point::new(80.0, 10.0), ID)
}

/// A field and a text area whose part states a transition and no fades go
/// along it from white to red under the pointer, over 100 ms. Without the
/// code each is red at the first frame, and no list names the transition.
#[test]
fn a_field_goes_along_its_transition() -> TestResult {
    use native_theme::InputRule;

    let hover = WidgetState::HOVER;
    let field = reddened(Preset::Adwaita, hover, |patch, states, part| {
        patch.input(InputRule::new().states(states).field(part))
    });
    let area = reddened(Preset::Adwaita, hover, |patch, states, part| {
        patch.text_area(InputRule::new().states(states).field(part))
    });
    let content = iced_widget::text_editor::Content::new();
    let area: El<'_> = crate::widgets::TextArea::new(&area, &content)?
        .on_action(|_| ())
        .height(Length::Fixed(100.0))
        .into();
    for (element, what) in [(ours(&field, "", |field| field)?, "field"), (area, "area")] {
        let mut t = Timed::new(element, SIZE)?;
        let point = (80, 10);
        let over = mouse::Cursor::Available(Point::new(80.0, 10.0));
        for (ms, cursor, share) in [
            (0, mouse::Cursor::Unavailable, 0.0),
            (1000, over, 0.0),
            (1050, over, 0.5),
            (1200, over, 1.0),
        ] {
            let shown = t.at(ms, cursor).px(point);
            assert_between(
                shown,
                [255; 3],
                [255, 0, 0],
                share,
                &format!("{what}, {ms}"),
            );
        }
    }
    Ok(())
}

/// Where a theme states a fade of a field's fill, the fill fades as its
/// line does: half-way 50 ms after the pointer came, whole at 100 ms and
/// half-way back 50 ms after it left.
#[test]
fn a_stated_fill_fade_mixes_the_fill() -> TestResult {
    use native_theme::{FadeDrawn, FlagFade, Paint, PartStated, Timing, Transition};
    let fade = FlagFade::new(
        WidgetState::HOVER,
        WidgetState::NONE,
        PartStated::FILL,
        FadeDrawn::Both,
        Transition {
            duration_ms: 100,
            delay_ms: 0,
            timing: Timing::Linear,
        },
    );
    let fill = |r, g, b| PartPatch::new().fill(Paint::Solid(native_theme::Color::rgb(r, g, b)));
    let rest = fill(1.0, 1.0, 0.0).fades(Some(Arc::from([fade])));
    let hovered = || fill(0.0, 0.0, 1.0);
    let rule = native_theme::InputRule::new;
    let patch = ThemePatch::new()
        .input(rule().field(rest.clone()))
        .input(rule().states(WidgetState::HOVER).field(hovered()))
        .text_area(rule().field(rest))
        .text_area(rule().states(WidgetState::HOVER).field(hovered()));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let content = iced_widget::text_editor::Content::with_text("text");
    let area: El<'_> = Element::new(
        crate::widgets::TextArea::new(&r, &content)?
            .on_action(|_| ())
            .height(Length::Fixed(40.0)),
    );
    let (yellow, blue) = ([255, 255, 0], [0, 0, 255]);
    let none = mouse::Cursor::Unavailable;
    let over = mouse::Cursor::Available(Point::new(80.0, 10.0));
    for (what, element) in [("field", ours(&r, "text", |field| field)?), ("area", area)] {
        let mut t = Timed::new(element, SIZE)?;
        let at = (140, 6);
        assert_eq!(t.at(0, none).px(at), yellow, "{what}");
        let _ = t.at(100, over);
        assert_between(t.at(150, over).px(at), yellow, blue, 0.5, what);
        assert_eq!(t.at(200, over).px(at), blue, "{what}");
        let _ = t.at(300, none);
        assert_between(t.at(350, none).px(at), yellow, blue, 0.5, what);
        assert_eq!(t.at(400, none).px(at), yellow, "{what}");
    }
    Ok(())
}

/// The fields' lines change in one frame where the theme was resolved for
/// less motion than full, and where a field is disabled under the pointer.
#[test]
fn less_motion_and_disabling_change_the_line_at_once() -> TestResult {
    let (line, none) = ((0, 10), mouse::Cursor::Unavailable);
    let over = mouse::Cursor::Available(Point::new(80.0, 10.0));
    for motion in [
        native_theme::MotionPreference::None,
        native_theme::MotionPreference::Reduced,
    ] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_motion(motion));
        let mut t = Timed::new(ours(&r, "text", |field| field)?, SIZE)?;
        let rest = t.at(0, none).px(line);
        let hovered = t.at(100, over).px(line);
        assert!(!t.redraw, "{motion:?}");
        assert_ne!(rest, hovered, "{motion:?}");
        assert_eq!(t.at(101, over).px(line), hovered, "{motion:?}");
        assert_eq!(t.at(200, none).px(line), rest, "{motion:?}");
    }
    let r = kde();
    let disabled = || -> Result<El<'static>, Unmapped> {
        Ok(Element::new(
            TextField::new(&r, "", "text")?.width(160.0).size(14.0),
        ))
    };
    let mut off = Timed::new(disabled()?, SIZE)?;
    let want = off.at(0, over).px(line);
    let mut t = Timed::new(ours(&r, "text", |field| field)?, SIZE)?;
    let _ = t.at(0, over);
    let _ = t.at(200, over);
    t.window.rebuild(disabled()?);
    assert_eq!(t.at(210, over).px(line), want);
    Ok(())
}

const SIZE: Size = Size::new(200.0, 40.0);
const ID: &str = "field";

/// Our field as a bare widget (no focus ring round it), focusable as
/// [`ID`].
fn ours(
    r: &ResolvedTheme,
    value: &'static str,
    change: impl Fn(TextField<'static, (), iced::Renderer>) -> TextField<'static, (), iced::Renderer>,
) -> Result<El<'static>, Unmapped> {
    let field = TextField::new(r, "", value)?
        .on_input(|_| ())
        .id(ID)
        .width(160.0)
        .size(14.0);
    Ok(Element::new(change(field)))
}

/// iced's own field in the field style, as [`ours`] sets it.
fn icy(
    r: &ResolvedTheme,
    value: &'static str,
    change: impl Fn(
        TextInput<'static, (), Theme, iced::Renderer>,
    ) -> TextInput<'static, (), Theme, iced::Renderer>,
) -> Result<El<'static>, Unmapped> {
    let input = TextInput::new("", value)
        .style(crate::styles::text_input(r)?)
        .on_input(|_| ())
        .id(ID)
        .width(160.0)
        .size(14.0);
    Ok(Element::new(change(input)))
}

/// Under a theme without a raster rule of its own a field's fill and line are
/// iced's one quad: the field is drawn pixel for pixel as iced's own.
#[test]
fn a_fields_fill_and_line_are_iceds_one_quad() -> TestResult {
    for preset in Preset::ALL.iter().copied() {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = native_theme::Theme::preset(preset).resolve(&context);
            if r.layout.raster_rule.is_some() {
                continue;
            }
            for scale in [1.0, 1.5] {
                let ours = Window::new(ours(&r, "", |f| f)?, SIZE)?.shot(scale);
                let icy = Window::new(icy(&r, "", |f| f)?, SIZE)?.shot(scale);
                assert!(ours == icy, "{preset:?} {:?} at {scale}", context.scheme);
            }
        }
    }
    Ok(())
}

/// `element`, focused (its cursor at the end of its value), the graphemes
/// `selected` selected, and redrawn `after` it took the focus, drawn at
/// `scale`.
fn focused_shot(
    element: El<'_>,
    selected: Option<(usize, usize)>,
    after: Duration,
    scale: f32,
) -> Result<Vec<u8>, String> {
    let mut window = Window::new(element, SIZE)?;
    window.focus(ID);
    let focused = Instant::now();
    if let Some((start, end)) = selected {
        window.operate(&mut text_operation::select_range(
            widget::Id::new(ID),
            start,
            end,
        ));
    }
    let _ = window.redraw_at(focused + after);
    Ok(window.shot(scale))
}

/// K957: Tab into a field of a theme stating `input.interaction`
/// `QLineEdit` (kde-breeze), `focus_next_by_tab`, selects all its text, and
/// so does Shift+Tab's `focus_previous_by_tab` (K1157); iced's own
/// `focus_next`, a Tab key the field saw before it, and a theme stating no
/// interaction (adwaita) leave iced's caret at the end.
#[test]
fn tab_into_a_qt_field_selects_all_its_text() -> TestResult {
    let adwaita = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let value = Value::new("abc");
    let all = cursor::State::Selection { start: 0, end: 3 };
    let end = cursor::State::Index(3);
    let tab_key = || {
        crate::widgets::drop_down::tests::held_key(
            keyboard::Key::Named(keyboard::key::Named::Tab),
            None,
            false,
            keyboard::Modifiers::default(),
        )
    };
    type Move = fn() -> Box<dyn Operation>;
    let next: Move = || Box::new(super::super::focus_next_by_tab());
    let previous: Move = || Box::new(super::super::focus_previous_by_tab());
    let iced_next: Move = || Box::new(focusable::focus_next());
    for (r, key, operation, want, what) in [
        (kde(), false, next, all, "Tab, QLineEdit"),
        (kde(), false, previous, all, "Shift+Tab"),
        (
            adwaita.clone(),
            false,
            previous,
            end,
            "Shift+Tab, none stated",
        ),
        (
            kde(),
            true,
            iced_next,
            end,
            "a Tab key, then iced's focus_next",
        ),
        (adwaita, false, next, end, "Tab, no interaction stated"),
    ] {
        let mut window = Window::new(ours(&r, "abc", |f| f)?, SIZE)?;
        if key {
            let _ = window.event(tab_key(), mouse::Cursor::Unavailable);
        }
        window.operate_chained(operation());
        let (focused, cursor) = input_of::<Paragraph>(&window.tree).ok_or("no field")?;
        assert!(focused, "{what}: focused");
        assert_eq!(cursor.state(&value), want, "{what}");
    }
    Ok(())
}

/// Two of [`ours`] under kde-breeze, ids `a` and `b`, each holding "abc",
/// one over the other.
fn two_fields() -> Result<El<'static>, Unmapped> {
    let r = kde();
    let field = |id: &'static str| -> Result<El<'static>, Unmapped> {
        Ok(Element::new(
            TextField::new(&r, "", "abc")?
                .on_input(|_| ())
                .id(id)
                .width(160.0)
                .size(14.0),
        ))
    };
    Ok(iced_widget::column![field("a")?, field("b")?].into())
}

/// The focus and cursor state of field `index` of [`two_fields`].
fn field_of(window: &Window<'_>, index: usize) -> Option<(bool, cursor::State)> {
    let value = Value::new("abc");
    let tree = window.tree.children.get(index)?;
    input_of::<Paragraph>(tree).map(|(focused, cursor)| (focused, cursor.state(&value)))
}

/// The Tab operations move as iced's `focus_next` and `focus_previous`,
/// but wrap straight round (the rulings of 2026-12-26, R-2b): from field
/// `b`, the last, Tab focuses `a`, the first, which selects all its text
/// (K957) and leaves `b`; from `a`, Shift+Tab focuses `b`, all selected
/// (K1157), and leaves `a`; Tab from `a` focuses `b`, all selected.
#[test]
fn a_tab_wraps_round_and_selects_all_in_the_field_it_reaches() -> TestResult {
    let all = cursor::State::Selection { start: 0, end: 3 };
    let mut window = Window::new(two_fields()?, SIZE)?;
    window.focus("b");
    window.operate_chained(super::super::focus_next_by_tab());
    assert_eq!(field_of(&window, 0), Some((true, all)), "Tab round into a");
    assert_eq!(field_of(&window, 1).map(|f| f.0), Some(false), "b left");
    window.operate_chained(super::super::focus_previous_by_tab());
    assert_eq!(
        field_of(&window, 1),
        Some((true, all)),
        "Shift+Tab round into b"
    );
    assert_eq!(field_of(&window, 0).map(|f| f.0), Some(false), "a left");
    window.focus("a");
    window.operate_chained(super::super::focus_next_by_tab());
    assert_eq!(field_of(&window, 1), Some((true, all)), "Tab into b");
    Ok(())
}

/// K1163: in a window whose only focusable widget is
/// the field "hello" under kde-breeze, Tab and Shift+Tab keep the focus
/// there and change nothing, the caret at 2 kept, and "ll" (2 to 4)
/// selected kept.
#[test]
fn a_tab_onto_the_only_field_changes_nothing() -> TestResult {
    let r = kde();
    let value = Value::new("hello");
    type Move = fn() -> Box<dyn Operation>;
    let next: Move = || Box::new(super::super::focus_next_by_tab());
    let previous: Move = || Box::new(super::super::focus_previous_by_tab());
    let caret: Move = || Box::new(text_operation::move_cursor_to(widget::Id::new(ID), 2));
    let ll: Move = || Box::new(text_operation::select_range(widget::Id::new(ID), 2, 4));
    for (place, want) in [
        (caret, cursor::State::Index(2)),
        (ll, cursor::State::Selection { start: 2, end: 4 }),
    ] {
        for (operation, what) in [(next, "Tab"), (previous, "Shift+Tab")] {
            let mut window = Window::new(ours(&r, "hello", |f| f)?, SIZE)?;
            window.focus(ID);
            window.operate_chained(place());
            window.operate_chained(operation());
            let (focused, cursor) = input_of::<Paragraph>(&window.tree).ok_or("no field")?;
            assert!(focused, "{what}: focused");
            assert_eq!(cursor.state(&value), want, "{what}");
        }
    }
    Ok(())
}

/// A Tab's select-all ends with its move (the rulings of 2026-12-26,
/// R-2b): after Tab's move into `a` or Shift+Tab's into `b`, or a Tab key
/// that started no move, then 0, 1 or 5 frames, a focus by code of the
/// other field leaves iced's caret at its end.
#[test]
fn a_focus_by_code_after_a_tab_selects_nothing() -> TestResult {
    let end = cursor::State::Index(3);
    type Move = fn() -> Box<dyn Operation>;
    let next: Move = || Box::new(super::super::focus_next_by_tab());
    let previous: Move = || Box::new(super::super::focus_previous_by_tab());
    for (before, (id, index), what) in [
        (Some(next), ("b", 1), "Tab"),
        (Some(previous), ("a", 0), "Shift+Tab"),
        (None, ("b", 1), "a Tab key alone"),
    ] {
        for frames in [0, 1, 5] {
            let mut window = Window::new(two_fields()?, SIZE)?;
            let _ = window.event(
                crate::widgets::drop_down::tests::held_key(
                    keyboard::Key::Named(keyboard::key::Named::Tab),
                    None,
                    false,
                    keyboard::Modifiers::default(),
                ),
                mouse::Cursor::Unavailable,
            );
            if let Some(operation) = before {
                window.operate_chained(operation());
                assert_eq!(
                    field_of(&window, 1 - index).map(|f| f.0),
                    Some(true),
                    "{what}: precondition, the move focuses the field"
                );
            }
            for _ in 0..frames {
                let _ = window.redraw_at(Instant::now());
            }
            window.focus(id);
            assert_eq!(
                field_of(&window, index),
                Some((true, end)),
                "{what}, {frames} frames, then {id} by code"
            );
        }
    }
    Ok(())
}

/// Escape with the focus in the field, its caret at 3 or characters 2 to 7
/// selected: the key goes on to the parent, and the focus, the text, the
/// caret and the selection stay, after one press and after a second, as
/// Qt's line edit leaves them (K264).
#[test]
fn escape_leaves_the_field_as_it_is() -> TestResult {
    let r = kde();
    let id = widget::Id::new(ID);
    for (what, mut place) in [
        (
            "the caret at 3",
            Box::new(text_operation::move_cursor_to(id.clone(), 3)) as Box<dyn Operation>,
        ),
        (
            "2 to 7 selected",
            Box::new(text_operation::select_range(id.clone(), 2, 7)),
        ),
    ] {
        let mut window = Window::new(ours(&r, "hello world", |f| f)?, SIZE)?;
        window.focus(ID);
        window.operate(place.as_mut());
        let before = input_of::<Paragraph>(&window.tree).ok_or("no field")?;
        assert!(before.0, "{what}: precondition");
        for press in 1..=2 {
            let escape = window.event(
                crate::widgets::drop_down::tests::key_event(
                    keyboard::Key::Named(keyboard::key::Named::Escape),
                    None,
                    false,
                ),
                mouse::Cursor::Unavailable,
            );
            assert!(!escape.captured, "{what}, press {press}: the key goes on");
            assert_eq!(escape.published, 0, "{what}, press {press}: no input");
            assert_eq!(
                input_of::<Paragraph>(&window.tree),
                Some(before),
                "{what}, press {press}: the focus, caret and selection stay"
            );
        }
    }
    Ok(())
}

/// A clipboard of one text, the standard one.
#[derive(Debug, Default)]
pub(crate) struct Clip(pub(crate) Option<String>);

impl clipboard::Clipboard for Clip {
    fn read(&self, kind: clipboard::Kind) -> Option<String> {
        (kind == clipboard::Kind::Standard)
            .then(|| self.0.clone())
            .flatten()
    }

    fn write(&mut self, kind: clipboard::Kind, contents: String) {
        if kind == clipboard::Kind::Standard {
            self.0 = Some(contents);
        }
    }
}

/// kde-more.md K1171, under kde-breeze's `input.interaction` `QLineEdit`:
/// in a field holding "alpha beta gamma", "beta" (6..10) selected, the
/// clipboard "CLIP", Ctrl+Insert copies "beta", the text kept; Shift+Insert
/// replaces it by "CLIP"; Shift+Delete cuts it, "alpha  gamma" and "beta"
/// on the clipboard. With the caret at 6 and nothing selected Shift+Delete
/// deletes nothing. (The field has no read-only state.) The same under
/// `WinUiTextBox` (windows.md E67, which states the three keys; that
/// nothing selected is not read there, and is as Qt has it). Under a theme
/// stating no interaction (adwaita) the three are iced's own: Ctrl+Insert
/// copies nothing.
#[test]
fn ctrl_insert_shift_insert_and_shift_delete_copy_paste_and_cut() -> TestResult {
    use crate::widgets::drop_down::tests::held_key;
    use keyboard::key::Named;
    let id = widget::Id::new(ID);
    let key = |named: Named, modifiers: keyboard::Modifiers| {
        held_key(keyboard::Key::Named(named), None, false, modifiers)
    };
    let (ctrl, shift) = (keyboard::Modifiers::CTRL, keyboard::Modifiers::SHIFT);
    // Whether the last press was taken.
    let captured = std::cell::Cell::new(false);
    // What a press leaves: the values published and the clipboard.
    let pressed = |r: &ResolvedTheme,
                   range: Option<(usize, usize)>,
                   named: Named,
                   modifiers: keyboard::Modifiers|
     -> Result<(Vec<String>, Option<String>), Box<dyn std::error::Error>> {
        let values: Rc<std::cell::RefCell<Vec<String>>> = Rc::default();
        let push = Rc::clone(&values);
        let field = TextField::new(r, "", "alpha beta gamma")?
            .on_input(move |value: String| push.borrow_mut().push(value))
            .id(ID)
            .width(240.0)
            .size(14.0);
        let mut window = Window::new(Element::new(field), SIZE)?;
        window.focus(ID);
        let mut place: Box<dyn Operation> = match range {
            Some((start, end)) => Box::new(text_operation::select_range(id.clone(), start, end)),
            None => Box::new(text_operation::move_cursor_to(id.clone(), 6)),
        };
        window.operate(place.as_mut());
        let mut clip = Clip(Some("CLIP".to_owned()));
        let held = Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
        let _ = window.event_with(held, mouse::Cursor::Unavailable, &mut clip);
        let handled =
            window.event_with(key(named, modifiers), mouse::Cursor::Unavailable, &mut clip);
        captured.set(handled.captured);
        let values = values.borrow().clone();
        Ok((values, clip.0))
    };
    let beta = Some((6, 10));
    let clip = |text: &str| Some(text.to_owned());
    let mut windows = kde();
    windows.input.interaction = Some(native_theme::InputInteraction::WinUiTextBox);
    for r in [kde(), windows] {
        let named = r.input.interaction;
        assert_eq!(
            pressed(&r, beta, Named::Insert, ctrl)?,
            (vec![], clip("beta")),
            "{named:?}: Ctrl+Insert"
        );
        assert_eq!(
            pressed(&r, beta, Named::Insert, shift)?,
            (vec!["alpha CLIP gamma".to_owned()], clip("CLIP")),
            "{named:?}: Shift+Insert"
        );
        assert_eq!(
            pressed(&r, beta, Named::Delete, shift)?,
            (vec!["alpha  gamma".to_owned()], clip("beta")),
            "{named:?}: Shift+Delete"
        );
        assert_eq!(
            pressed(&r, None, Named::Delete, shift)?,
            (vec![], clip("CLIP")),
            "{named:?}: Shift+Delete, nothing selected"
        );
        assert!(
            captured.get(),
            "{named:?}: Shift+Delete, nothing selected, taken"
        );
    }
    let adwaita = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    assert_eq!(
        pressed(&adwaita, beta, Named::Insert, ctrl)?,
        (vec![], clip("CLIP")),
        "adwaita's Ctrl+Insert"
    );
    Ok(())
}

/// O3's comparison: iced's own field, its text, caret and selection drawn
/// by iced, against ours, the caret's and the selected text's colours the
/// text's: the same pixels for a short value, one longer than the field
/// (scrolled, the cursor at its end), one aligned right, a secure one, and
/// a selection in the middle of a short and of a scrolled value (the text
/// drawn in three pieces), at scales 1 and 2, on a line of whole pixels. The
/// carets of the scrolled value and the one aligned right, which iced draws
/// across two columns and the field on whole ones
/// ([`field_caret_covers_whole_device_columns`]), are hidden by their blink.
#[test]
fn text_and_caret_at_icy_pixels() -> TestResult {
    let mut r = kde();
    let color = r.input.text(WidgetState::NONE).color;
    r.colors.caret = color;
    r.colors.text_selection.foreground = color;
    type Change<T> = fn(T) -> T;
    type Case = (
        &'static str,
        &'static str,
        Option<(usize, usize)>,
        Change<TextField<'static, (), iced::Renderer>>,
        Change<TextInput<'static, (), Theme, iced::Renderer>>,
    );
    let long = "A value much longer than the field shows at once";
    let cases: [Case; 6] = [
        ("short", "Short", None, |f| f, |i| i),
        ("scrolled", long, None, |f| f, |i| i),
        (
            "right-aligned",
            "Right",
            None,
            |f| f.align_x(alignment::Horizontal::Right),
            |i| i.align_x(alignment::Horizontal::Right),
        ),
        (
            "secure",
            "password",
            None,
            |f| f.secure(true),
            |i| i.secure(true),
        ),
        ("selected", "Hello world again", Some((6, 11)), |f| f, |i| i),
        ("selected, scrolled", long, Some((30, 44)), |f| f, |i| i),
    ];
    let line = text::LineHeight::Absolute(Pixels(18.0));
    for (name, value, selected, field, input) in cases {
        let after = match name {
            "scrolled" | "right-aligned" => Duration::from_millis(750),
            _ => Duration::ZERO,
        };
        for scale in [1.0, 2.0] {
            let theirs = icy(&r, value, |i| input(i).line_height(line))?;
            let theirs = focused_shot(theirs, selected, after, scale)?;
            let mine = ours(&r, value, |f| field(f).line_height(line))?;
            let mine = focused_shot(mine, selected, after, scale)?;
            let differing = theirs
                .chunks(4)
                .zip(mine.chunks(4))
                .filter(|(a, b)| a != b)
                .count();
            assert_eq!(differing, 0, "{name} at {scale}: {differing} pixels differ");
        }
    }
    Ok(())
}

/// Whether `pixel` lies, channel by channel, between `a` and `b`, within
/// `slack`.
fn between(pixel: [u8; 3], a: Color, b: Color, slack: f32) -> bool {
    let a = a.into_rgba8();
    let b = b.into_rgba8();
    (0..3).all(|c| {
        let (lo, hi) = (a[c].min(b[c]), a[c].max(b[c]));
        let p = f32::from(pixel[c]);
        p >= f32::from(lo) - slack && p <= f32::from(hi) + slack
    })
}

/// A selection in the middle: the glyphs inside it in
/// `colors.text_selection.foreground` over its fill, with no pixel darker
/// than both (no edge of the text's colour round the light glyphs), and the
/// glyphs outside it in the text's colour over the field's fill.
#[test]
fn selected_text_in_two_colours() -> TestResult {
    let r = kde();
    let look = text_look(&r)?;
    let style =
        crate::styles::text_input(&r)?(&Theme::Light, Status::Focused { is_hovered: false });
    let iced_core::Background::Color(field) = style.background else {
        return Err("the field's fill is a colour".into());
    };
    let mut window = Window::new(ours(&r, "Hello world again", |f| f)?, SIZE)?;
    window.focus(ID);
    window.operate(&mut text_operation::select_range(
        widget::Id::new(ID),
        6,
        11,
    ));
    let _ = window.redraw_at(Instant::now());
    let scale = 2.0;
    let shot = window.shot(scale);

    let text = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no text box")?
        .bounds();
    let state = state_of::<State<Paragraph>>(&window.tree).ok_or("no state")?;
    let column = |i| text.x + caret_and_scroll(state.value.raw(), text.width, i).0;
    let (from, to) = (column(6), column(11));
    let (top, bottom) = (text.y, text.y + text.height);

    let (mut inside, mut light, mut outside, mut dark) = (0, 0, 0, 0);
    for y in ((top * scale).ceil() as u32)..((bottom * scale).floor() as u32) {
        for x in ((text.x * scale).ceil() as u32)..((column(17) * scale).floor() as u32) {
            let fx = x as f32 / scale;
            let pixel = window.pixel(&shot, scale, x, y).ok_or("outside the shot")?;
            // A pixel the boundary between the runs crosses belongs to
            // neither.
            if (fx - from).abs() < 1.0 / scale || (fx - to).abs() < 1.0 / scale {
                continue;
            }
            if fx > from && fx < to {
                inside += 1;
                assert!(
                    between(pixel, style.selection, look.selected, 1.0),
                    "inside the selection at ({x}, {y}): {pixel:?}"
                );
                if pixel.iter().all(|&c| c > 240) {
                    light += 1;
                }
            } else {
                outside += 1;
                assert!(
                    between(pixel, field, style.value, 1.0),
                    "outside the selection at ({x}, {y}): {pixel:?}"
                );
                if pixel.iter().all(|&c| c < 100) {
                    dark += 1;
                }
            }
        }
    }
    assert!(inside > 0 && outside > 0);
    assert!(
        light > 20,
        "the selected glyphs are drawn light: {light} pixels"
    );
    assert!(dark > 20, "the other glyphs are drawn dark: {dark} pixels");
    Ok(())
}

/// The rows of the text box that differ between the shots `a` and `b` of
/// `window` at `scale`: the first and the one past the last.
fn rows_differing(
    window: &Window<'_>,
    (a, b): (&[u8], &[u8]),
    scale: f32,
    within: Rectangle,
) -> Option<(u32, u32)> {
    let (left, right) = (within.x * scale, (within.x + within.width) * scale);
    let (top, bottom) = (within.y * scale, (within.y + within.height) * scale);
    let differs = |y: u32| {
        (left.floor() as u32..right.ceil() as u32)
            .any(|x| window.pixel(a, scale, x, y) != window.pixel(b, scale, x, y))
    };
    let rows: Vec<u32> = (top.floor() as u32..bottom.ceil() as u32)
        .filter(|&y| differs(y))
        .collect();
    Some((*rows.first()?, rows.last()? + 1))
}

/// A field as high as the theme states (`input.field`'s least height): its
/// caret and its selection are as many device pixels high as the text's own
/// line (K73) is nearest to, each row as full of their colour as the middle
/// one, in the middle of the text box, however high that is, also where the
/// field lies between two device pixels. Laid at the line's own height they
/// touch one row more, their first and last partly covered.
#[test]
fn caret_and_selection_are_as_high_as_the_texts_line() -> TestResult {
    const TALL: Size = Size::new(200.0, 80.0);
    let mut raised = Vec::new();
    for preset in Preset::ALL {
        let mut r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
        r.caret.blink_on_ms = Some(500);
        r.caret.blink_off_ms = Some(500);
        r.caret.fade_ms = None;
        let line = theme_text_line(&r).ok_or("no size")?;
        let padding = crate::input_padding(&r)?;
        let scales = [1.0, 1.25, 1.5, 2.0];
        for (scale, lowered) in scales
            .into_iter()
            .flat_map(|scale| [(scale, 0.0), (scale, 0.3)])
        {
            let what = format!("{preset:?} at {scale}, {lowered} down");
            // No ring: the macOS presets' reaches 2 into the field and lies
            // over the rows at the top.
            let field: El<'_> = TextField::new(&r, "", "  ")?
                .with_rings((None, None))
                .in_theme_text(&r, padding)
                .on_input(|_| ())
                .id(ID)
                .width(160.0)
                .into();
            let lower = iced_widget::container(field).padding(Padding {
                top: lowered,
                ..Padding::ZERO
            });
            let scaled = crate::widgets::window_scale(Some(scale), Element::from(lower));
            let mut window = Window::new(scaled, TALL)?;
            let text = Layout::new(&window.node)
                .children()
                .next()
                .and_then(|field| field.children().next())
                .ok_or("no text box")?
                .bounds();
            window.focus(ID);
            let now = Instant::now();
            let _ = window.redraw_at(now + Duration::from_millis(1250));
            let shown = window.shot(scale);
            let _ = window.redraw_at(now + Duration::from_millis(1750));
            let hidden = window.shot(scale);
            let caret = rows_differing(&window, (&shown, &hidden), scale, text);
            window.operate(&mut text_operation::select_all(widget::Id::new(ID)));
            let _ = window.redraw_at(now + Duration::from_millis(1750));
            let selected = window.shot(scale);
            let selection = rows_differing(&window, (&selected, &hidden), scale, text);
            let want = (line.min(text.height) * scale + crate::scale::WHOLE).round();
            for (part, rows, on) in [
                ("caret", caret, &shown),
                ("selection", selection, &selected),
            ] {
                let (top, bottom) = rows.ok_or(format!("{what}: no {part}"))?;
                assert_eq!(
                    (bottom - top) as f32,
                    want,
                    "{what}: the {part}'s rows, the line {line}, the box {}",
                    text.height
                );
                let pixel = |shot: &[u8], x, y| window.pixel(shot, scale, x, y);
                let middle = top.midpoint(bottom);
                let across: Vec<u32> = (0..(TALL.width * scale) as u32)
                    .filter(|&x| pixel(on, x, middle) != pixel(&hidden, x, middle))
                    .collect();
                let x = *across.get(across.len() / 2).ok_or("no column")?;
                for y in top..bottom {
                    assert_eq!(
                        pixel(on, x, y),
                        pixel(on, x, middle),
                        "{what}: the {part}'s row {y} of {top} to {bottom}"
                    );
                }
                let (above, below) = (
                    top as f32 - text.y * scale,
                    (text.y + text.height) * scale - bottom as f32,
                );
                assert!(
                    (above - below).abs() <= 2.0,
                    "{what}: the {part} {above} below the box's top, {below} above its foot"
                );
            }
            if text.height > line + 2.0 && !raised.contains(preset) {
                raised.push(*preset);
            }
        }
    }
    assert!(!raised.is_empty(), "no preset raises the line");
    Ok(())
}

/// The field's caret fills whole device pixels across, as the area's
/// (`area_caret_covers_whole_device_columns`): `caret.width` 1 is one column
/// at 1, 1.25 and, its half rounded up, two at 1.5 and 2, each in
/// `colors.caret`, the first the one the end of the text lies in, also where
/// the text is moved by its alignment or its scroll. Placed at a whole
/// logical pixel and then moved it covers two columns in part at 1.25, and
/// at 1 in a field aligned right.
#[test]
fn field_caret_covers_whole_device_columns() -> TestResult {
    let mut r = kde();
    r.colors.caret = r.input.text(WidgetState::NONE).color;
    let caret = text_look(&r)?.caret;
    let long = "A value much longer than the field shows at once";
    let (left, right) = (alignment::Horizontal::Left, alignment::Horizontal::Right);
    for (value, align) in ["", "i", "il", "ilt", "iltf", "iltfr", long]
        .into_iter()
        .flat_map(|value| [(value, left), (value, right)])
    {
        for (scale, columns) in [(1.0_f32, 1), (1.25, 1), (1.5, 2), (2.0, 2)] {
            let what = format!("{value:?} {align:?} at {scale}");
            let field = ours(&r, value, |field| field.align_x(align))?;
            let scaled = crate::widgets::window_scale(Some(scale), field);
            let mut window = Window::new(scaled, SIZE)?;
            window.focus(ID);
            let now = Instant::now();
            let _ = window.redraw_at(now + Duration::from_millis(1250));
            let shown = window.shot(scale);
            let _ = window.redraw_at(now + Duration::from_millis(1750));
            let hidden = window.shot(scale);
            let text = Layout::new(&window.node)
                .children()
                .next()
                .ok_or("no text box")?
                .bounds();
            let state = state_of::<State<Paragraph>>(&window.tree).ok_or("no state")?;
            let (end, scroll) = caret_and_scroll(state.value.raw(), text.width, value.len());
            let long = state.value.min_width();
            let at = text.x + end + alignment_offset(text.width, long, align) - scroll;
            let y = (text.center_y() * scale) as u32;
            let drawn: Vec<(u32, [u8; 3])> = (0..(SIZE.width * scale) as u32)
                .filter_map(|x| {
                    let [on, off] = [&shown, &hidden].map(|s| window.pixel(s, scale, x, y));
                    (on != off).then_some((x, on?))
                })
                .collect();
            assert_eq!(drawn.len(), columns, "{what}: {drawn:?}");
            let first = drawn.first().ok_or("no column")?.0 as f32;
            assert!(
                (-0.01..1.01).contains(&(at * scale - first)),
                "{what}: from column {first}, the text's end at {}",
                at * scale
            );
            for (x, pixel) in drawn {
                assert!(
                    between(pixel, caret, caret, 2.0),
                    "{what}: column {x}: {pixel:?}"
                );
            }
        }
    }
    Ok(())
}

/// The caret by the clock's time: shown 250 ms after the field gained the
/// focus, hidden at 750, shown again at 1250 (KDE's 500/500), in
/// `colors.caret`.
#[test]
fn caret_follows_blink_at_given_times() -> TestResult {
    caret_at_times(&kde(), &[(250, true), (750, false), (1250, true)])
}

/// Whether the field focused under `r` shows its caret, in `colors.caret`
/// on each of the `caret.width` columns from the text's start (and not on
/// the next), at each of `times` (ms after it gained the focus).
fn caret_at_times(r: &ResolvedTheme, times: &[(u64, bool)]) -> TestResult {
    let look = text_look(r)?;
    let mut window = Window::new(ours(r, "", |f| f)?, SIZE)?;
    window.focus(ID);
    let changed = state_of::<State<Paragraph>>(&window.tree)
        .ok_or("no state")?
        .changed;
    let text = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no text box")?
        .bounds();
    let (x, y) = (text.x.floor() as u32, (text.y + text.height / 2.0) as u32);
    let caret = look.caret.into_rgba8();
    let wide = look.caret_width.round() as u32;
    for &(ms, shown) in times {
        let _ = window.redraw_at(changed + Duration::from_millis(ms));
        let shot = window.shot(1.0);
        for column in x..x.saturating_add(wide.max(1)) {
            let pixel = window.pixel(&shot, 1.0, column, y).ok_or("outside")?;
            assert_eq!(
                pixel == [caret[0], caret[1], caret[2]],
                shown,
                "at {ms} ms, column {column}: {pixel:?}"
            );
        }
        let past = window.pixel(&shot, 1.0, x.saturating_add(wide.max(1)), y);
        assert_ne!(past, Some([caret[0], caret[1], caret[2]]), "at {ms} ms");
    }
    Ok(())
}

/// A blink of 300 ms on and 700 off: hidden at 400 ms, where iced's own
/// (500 on, 500 off) shows it; and a blink of KDE's 500 and 500 that stops
/// after 1000 ms: shown for good at 1750, where iced's hides it.
#[test]
fn caret_follows_the_themes_blink_where_iceds_differs() -> TestResult {
    let mut r = kde();
    r.caret.blink_on_ms = Some(300);
    r.caret.blink_off_ms = Some(700);
    caret_at_times(&r, &[(100, true), (400, false), (1100, true)])?;
    let mut r = kde();
    r.caret.blink_timeout_ms = Some(1000);
    caret_at_times(&r, &[(750, false), (1750, true)])
}

/// A blink of 600 ms on and off with a fade of 300 (GN-33, GN-74): whole at
/// 260 ms, the next frame asked for where the fade sets off; half way to
/// the field at 450 and 1050, each asking for the next frame. With no fade
/// drawn the caret would be whole at 450 and gone at 1050.
#[test]
fn the_fields_caret_fades_in_and_out() -> TestResult {
    let mut r = kde();
    r.caret.blink_on_ms = Some(600);
    r.caret.blink_off_ms = Some(600);
    r.caret.fade_ms = Some(300);
    let mut window = Window::new(ours(&r, "", |f| f)?, SIZE)?;
    window.focus(ID);
    let changed = state_of::<State<Paragraph>>(&window.tree)
        .ok_or("no state")?
        .changed;
    let text = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no text box")?
        .bounds();
    let (x, y) = (text.x.floor() as u32, (text.y + text.height / 2.0) as u32);
    let at = |ms| changed + Duration::from_millis(ms);
    // The field's line fades in first.
    for ms in [10, 250] {
        let _ = window.redraw_at(at(ms));
    }
    let mut pixels = Vec::new();
    for (ms, asked) in [
        (260, window::RedrawRequest::At(at(300))),
        (700, window::RedrawRequest::At(at(900))),
        (450, window::RedrawRequest::NextFrame),
        (1050, window::RedrawRequest::NextFrame),
    ] {
        let handled = window.redraw_at(at(ms));
        assert_eq!(handled.asked, asked, "at {ms}");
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

/// The press and the release of Home, a key a field takes.
pub(crate) fn home_key(pressed: bool) -> Event {
    let key = keyboard::Key::Named(keyboard::key::Named::Home);
    if pressed {
        crate::widgets::drop_down::tests::key_event(key, None, false)
    } else {
        Event::Keyboard(keyboard::Event::KeyReleased {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::default(),
        })
    }
}

/// `input.caret_typing` `SolidUntilRelease` (kde-breeze, K806, K954,
/// K955): a key held blinks from its press, hidden 750 ms after it, until
/// it repeats; the repeat starts the blink again, and Shift's press does
/// not, its release does; the key's release starts the blink again, shown
/// 250 ms after it and hidden 750 after; under no `caret_typing` the clock
/// alone shows it, hidden 750 ms after the key's press.
#[test]
fn a_held_key_blinks_the_fields_caret_until_it_repeats() -> TestResult {
    let r = kde();
    assert_eq!(r.input.caret_typing, Some(CaretTyping::SolidUntilRelease));
    let look = text_look(&r)?;
    let caret = look.caret.into_rgba8();
    let shown = |window: &mut Window<'_>, at: Instant| -> Result<bool, String> {
        let text = Layout::new(&window.node)
            .children()
            .next()
            .ok_or("no text box")?
            .bounds();
        let (x, y) = (text.x.floor() as u32, (text.y + text.height / 2.0) as u32);
        let _ = window.redraw_at(at);
        let shot = window.shot(1.0);
        let pixel = window.pixel(&shot, 1.0, x, y).ok_or("outside")?;
        Ok(pixel == [caret[0], caret[1], caret[2]])
    };
    let started = |window: &Window<'_>| -> Result<Instant, String> {
        Ok(state_of::<State<Paragraph>>(&window.tree)
            .ok_or("no state")?
            .changed)
    };
    let ms = Duration::from_millis;
    let mut window = Window::new(ours(&r, "", |f| f)?, SIZE)?;
    window.focus(ID);
    let _ = window.event(home_key(true), mouse::Cursor::Unavailable);
    let pressed = started(&window)?;
    assert!(shown(&mut window, pressed + ms(250))?, "held, at 250");
    assert!(!shown(&mut window, pressed + ms(750))?, "held, at 750");
    let home = keyboard::Key::Named(keyboard::key::Named::Home);
    let repeat = crate::widgets::drop_down::tests::key_event(home, None, true);
    let _ = window.event(repeat, mouse::Cursor::Unavailable);
    let repeated = started(&window)?;
    assert!(repeated > pressed, "the repeat starts the blink again");
    assert!(shown(&mut window, repeated + ms(250))?, "after the repeat");
    let shift = |pressed: bool| {
        let key = keyboard::Key::Named(keyboard::key::Named::Shift);
        if pressed {
            crate::widgets::drop_down::tests::held_key(key, None, false, keyboard::Modifiers::SHIFT)
        } else {
            Event::Keyboard(keyboard::Event::KeyReleased {
                key: key.clone(),
                modified_key: key,
                physical_key: keyboard::key::Physical::Unidentified(
                    keyboard::key::NativeCode::Unidentified,
                ),
                location: keyboard::Location::Left,
                modifiers: keyboard::Modifiers::default(),
            })
        }
    };
    let _ = window.event(shift(true), mouse::Cursor::Unavailable);
    assert_eq!(started(&window)?, repeated, "Shift's press keeps the phase");
    let _ = window.event(shift(false), mouse::Cursor::Unavailable);
    assert!(started(&window)? > repeated, "its release starts it again");
    let _ = window.event(home_key(false), mouse::Cursor::Unavailable);
    let released = started(&window)?;
    assert!(released > pressed, "the release starts the blink again");
    assert!(
        shown(&mut window, released + ms(250))?,
        "250 after the release"
    );
    assert!(
        !shown(&mut window, released + ms(750))?,
        "750 after the release"
    );
    // A key held as the window loses the focus sends the field no release:
    // the window's focus back, the blink runs.
    let mut window = Window::new(ours(&r, "", |f| f)?, SIZE)?;
    window.focus(ID);
    let _ = window.event(home_key(true), mouse::Cursor::Unavailable);
    for event in [window::Event::Unfocused, window::Event::Focused] {
        let _ = window.event(Event::Window(event), mouse::Cursor::Unavailable);
    }
    let back = started(&window)?;
    assert!(
        !shown(&mut window, back + ms(750))?,
        "held as the window lost the focus"
    );

    let mut r = kde();
    r.input.caret_typing = None;
    let mut window = Window::new(ours(&r, "", |f| f)?, SIZE)?;
    window.focus(ID);
    let _ = window.event(home_key(true), mouse::Cursor::Unavailable);
    let pressed = started(&window)?;
    assert!(!shown(&mut window, pressed + ms(750))?, "no typing stated");
    Ok(())
}

/// `caret.direction_mark` `QtFlag` (kde-breeze, K808) in `abc אבג`: at
/// positions 0 to 4 the flag points right, at 5 to 7 left; the caret at 4,
/// before the Hebrew, stands at the column the logical end, 7, takes, past
/// the one at 3; a line of Latin alone has no flag, nor one under no
/// `direction_mark`. Drawn at scales 1 and 2: the flag's pixels K808 reads
/// at position 0 in `colors.caret`, and the caret shown changes no pixel
/// but the stem's and the flag's.
#[test]
fn a_line_of_both_directions_flags_its_caret_as_k808_reads() -> TestResult {
    let r = kde();
    let mark = r.caret.direction_mark;
    assert_eq!(mark, Some(CaretDirectionMark::QtFlag));
    type Flags = Vec<Option<(f32, bool)>>;
    let flags_of = |text: &'static str, mark| -> Result<Flags, Box<dyn std::error::Error>> {
        let mut window = Window::new(ours(&r, text, |f| f)?, SIZE)?;
        window.focus(ID);
        let raw = state_of::<State<Paragraph>>(&window.tree)
            .ok_or("no state")?
            .value
            .raw();
        Ok((0..=text.chars().count())
            .map(|i| caret_flag(mark, raw, i))
            .collect())
    };
    let flags: Vec<(f32, bool)> = flags_of("abc אבג", mark)?
        .into_iter()
        .collect::<Option<_>>()
        .ok_or("a position with no flag")?;
    let ways: Vec<bool> = flags.iter().map(|flag| flag.1).collect();
    assert_eq!(ways, [false, false, false, false, false, true, true, true]);
    let x = |i: usize| flags.get(i).map(|flag| flag.0).ok_or("no position");
    assert_eq!(
        x(4)?,
        x(7)?,
        "the boundary stands where the logical end does"
    );
    assert!(x(3)? < x(4)?);
    assert!(
        flags_of("abc", mark)?.iter().all(Option::is_none),
        "Latin alone"
    );
    assert!(
        flags_of("abc אבג", None)?.iter().all(Option::is_none),
        "no mark"
    );

    let caret = text_look(&r)?.caret.into_rgba8();
    let caret = [caret[0], caret[1], caret[2]];
    // K808's pixels toward the right, from the stem's column and top row.
    let right_1: Vec<(i32, i32)> = vec![(1, 1), (2, 2), (1, 3)];
    let mut right_2 = Vec::new();
    for (row, from, to) in [
        (-1, -1, 0),
        (0, -1, 1),
        (1, 0, 2),
        (2, 0, 3),
        (3, 0, 4),
        (4, 0, 4),
        (5, 0, 3),
        (6, 0, 2),
        (7, -1, 1),
        (8, -1, 1),
    ] {
        right_2.extend((from..=to).map(|column| (column, row)));
    }
    for (scale, flag, stem_width) in [(1.0_f32, right_1, 1), (2.0, right_2, 2)] {
        let field = crate::widgets::window_scale(Some(scale), ours(&r, "abc אבג", |f| f)?);
        let mut window = Window::new(field, SIZE)?;
        window.focus(ID);
        window.operate(&mut text_operation::move_cursor_to(ID.into(), 0));
        let changed = state_of::<State<Paragraph>>(&window.tree)
            .ok_or("no state")?
            .changed;
        let text = Layout::new(&window.node)
            .children()
            .next()
            .ok_or("no text box")?
            .bounds();
        let s = ((text.x + x(0)?).floor() * scale).round() as i32;
        let t = (text.y * scale).round() as i32;
        // A second into the blink, past the focus line's fade.
        let _ = window.redraw_at(changed + Duration::from_millis(1250));
        let shown = window.shot(scale);
        let _ = window.redraw_at(changed + Duration::from_millis(1750));
        let hidden = window.shot(scale);
        let px = |shot: &[u8], (c, r): (i32, i32)| {
            window.pixel(shot, scale, u32::try_from(c).ok()?, u32::try_from(r).ok()?)
        };
        for &(dx, dy) in &flag {
            assert_eq!(
                px(&shown, (s + dx, t + dy)),
                Some(caret),
                "at {scale}, ({dx}, {dy})"
            );
        }
        let (width, height) = ((SIZE.width * scale) as i32, (SIZE.height * scale) as i32);
        // The stem's rows, its last one partly covered.
        let stem_rows = ((text.y + text.height) * scale).ceil() as i32 - t;
        let mut off = Vec::new();
        for row in 0..height {
            for column in 0..width {
                let (dx, dy) = (column - s, row - t);
                let on_stem = (0..stem_width).contains(&dx) && (0..stem_rows).contains(&dy);
                if px(&shown, (column, row)) != px(&hidden, (column, row))
                    && !(on_stem || flag.contains(&(dx, dy)))
                {
                    off.push((dx, dy));
                }
            }
        }
        assert!(
            off.is_empty(),
            "at {scale}, from ({s}, {t}): {off:?} changed"
        );
    }
    Ok(())
}

/// The flag K1031 read at every one of its two paragraphs' 40 positions:
/// against the paragraph's direction only where the characters on both
/// sides of the caret are resolved against it (positions 11 to 18 and 31
/// to 33 in both), else the paragraph's way, its end the paragraph's way
/// too.
#[test]
fn a_line_s_flag_points_as_k1031_reads() -> TestResult {
    let r = kde();
    let mark = r.caret.direction_mark;
    for (text, rtl) in [
        ("abcd efgh אבגד הוזח ijkl mnop שלום qrst", false),
        ("אבגד הוזח abcd efgh שלום אבגד ijkl הוזח", true),
    ] {
        let mut window = Window::new(ours(&r, text, |f| f)?, Size::new(600.0, SIZE.height))?;
        window.focus(ID);
        let raw = state_of::<State<Paragraph>>(&window.tree)
            .ok_or("no state")?
            .value
            .raw();
        let ways: Vec<Option<bool>> = (0..40)
            .map(|i| caret_flag(mark, raw, i).map(|(_, left)| left))
            .collect();
        let want: Vec<Option<bool>> = (0..40)
            .map(|i| {
                let against = (11..=18).contains(&i) || (31..=33).contains(&i);
                Some(against != rtl)
            })
            .collect();
        assert_eq!(ways, want, "{text:?}");
    }
    Ok(())
}

/// A caret `caret.width` 2 wide: both columns in `colors.caret`, the next
/// not.
#[test]
fn caret_is_as_wide_as_the_theme_states() -> TestResult {
    let mut r = kde();
    r.caret.width = Some(2.0);
    caret_at_times(&r, &[(250, true), (750, false)])
}

/// A field scrolled to its end: a click a quarter into a letter's drawn
/// box puts the cursor before that letter, so our scroll is iced's.
#[test]
fn click_lands_on_letter_after_scrolling() -> TestResult {
    let r = kde();
    let value = "The quick brown fox jumps over the lazy dog, twice over";
    let mut window = Window::new(ours(&r, value, |f| f)?, SIZE)?;
    window.focus(ID);
    let _ = window.redraw_at(Instant::now());
    let text = Layout::new(&window.node)
        .children()
        .next()
        .ok_or("no text box")?
        .bounds();
    let state = state_of::<State<Paragraph>>(&window.tree).ok_or("no state")?;
    let raw = state.value.raw();
    let scroll = caret_and_scroll(raw, text.width, value.len()).1;
    assert!(scroll > 0.0, "the value is longer than the field");
    let letters: Vec<(usize, f32, f32)> = [value.len() - 3, value.len() - 12, value.len() - 20]
        .into_iter()
        .map(|letter| {
            (
                letter,
                text.x + caret_and_scroll(raw, text.width, letter).0 - scroll,
                text.x + caret_and_scroll(raw, text.width, letter + 1).0 - scroll,
            )
        })
        .collect();
    for (letter, x0, x1) in letters {
        assert!(x0 >= text.x, "letter {letter} is shown");
        let at = Point::new(x0 + (x1 - x0) / 4.0, text.y + text.height / 2.0);
        let _ = window.event(
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            mouse::Cursor::Available(at),
        );
        let _ = window.event(
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            mouse::Cursor::Available(at),
        );
        let (_, cursor) = input_of::<Paragraph>(&window.tree).ok_or("no field")?;
        assert_eq!(
            cursor.state(&Value::new(value)),
            cursor::State::Index(letter),
            "a click at {at:?}"
        );
        // Back to the end, scrolled as before.
        window.operate(&mut text_operation::move_cursor_to_end(widget::Id::new(ID)));
        // Clicks this close are a double click to iced: wait one out.
        std::thread::sleep(Duration::from_millis(400));
    }
    Ok(())
}

/// A field without `on_input` takes no focus from a press, over all
/// presets, and one with it does.
#[test]
fn a_press_on_a_disabled_field_gives_it_no_focus() -> TestResult {
    for preset in Preset::ALL {
        let r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
        for enabled in [true, false] {
            let field: TextField<'_, (), iced::Renderer> = TextField::new(&r, "", "Text")?;
            let field = if enabled {
                field.on_input(|_| ())
            } else {
                field
            };
            let mut window = Window::new(field.width(120.0).into(), Size::new(200.0, 60.0))?;
            let on = mouse::Cursor::Available(Point::new(40.0, 12.0));
            let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
            let _ = window.event(press, on);
            assert_eq!(window.holds_focus(), enabled, "{preset:?}");
        }
    }
    Ok(())
}

/// The fill's end under the field's opaque line (round 28, item 3, by the
/// ruling on the fill's end; kde-more.md K215): kde-breeze lays
/// `input.field`'s line at the centre line, and a TextField's box, its fill
/// and line, is the box [`crate::part_box`] draws for `input.field` at the
/// same state on the same bounds, at rest, hovered, with the focus, with
/// the focus and hovered, and disabled, in both schemes; the fill ends at
/// the line's centre, its stated `stroke_inset` inside the box (probe FP:
/// 0.5005, K215).
#[test]
fn a_fields_fill_ends_where_its_parts_line_lies() -> TestResult {
    use crate::paint::tests::Recorder;
    let bounds = Rectangle::new(Point::new(10.0, 10.0), Size::new(150.0, 30.0));
    let painted = |look: &Look| {
        let mut recorder = Recorder::default();
        paint_part(&mut recorder, bounds, look);
        recorder.0
    };
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let r = native_theme::Theme::preset(Preset::KdeBreeze).resolve(&context);
        let field: TextField<'_, (), iced::Renderer> = TextField::new(&r, "", "")?;
        for (state, home) in BOX_STATES {
            let at = format!("{:?} {state:?}", context.scheme);
            let part = r.input.field(state);
            assert_eq!(line_align_of(&part, home)?, LineAlign::Center, "{at}");
            let ours = box_look(
                &field.style,
                &field.fades,
                &field.aligns,
                &Theme::Light,
                &PartFade::default(),
                state,
            );
            let theirs = Look::of(&part, "input.field(..)", None)?;
            let quads = painted(&ours);
            assert_eq!(quads, painted(&theirs), "{at}");
            let fill = quads
                .iter()
                .find(|(quad, _)| quad.border.width == 0.0)
                .ok_or("no fill")?;
            let line = quads
                .iter()
                .find(|(quad, _)| quad.border.width > 0.0)
                .ok_or("no line")?;
            let inset = part.stroke_inset.unwrap_or(line.0.border.width / 2.0);
            assert_eq!(part.stroke_inset, Some(0.5005), "{at}: probe FP's path");
            assert_eq!(fill.0.bounds.x, bounds.x + inset, "{at}");
        }
    }
    Ok(())
}
