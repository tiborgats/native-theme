use std::cell::RefCell;
use std::fmt::Debug;
use std::rc::Rc;

use iced_core::keyboard::{Key, Modifiers, key::Named};
use iced_core::widget::operation::text_input::select_all as select_all_of;
use iced_core::widget::operation::{Focusable, TextInput as Text, focusable};
use iced_core::{Color, Padding, Point};
use native_theme::{
    FontSize, IconPatch, InputPatch, InputRule, OsFont, Preset, SystemOverrides, ThemeContext,
    ThemePatch, WidgetPatchMap,
};

use super::*;
use crate::widgets::baseline::tests::{FIRA, SCALES, theme as fira_theme};
use crate::widgets::drop_down::tests::{held_key, key_event, near};
use crate::widgets::text_field::tests::{
    El, Handled, TestResult, Window, assert_focus_fades_from_the_hovered_line, kde, lined,
};
use crate::widgets::window_scale;

mod gtk;
mod keys;
mod row;
mod step_button;
mod winui;

const ID: &str = "number";
const SIZE: Size = Size::new(160.0, 60.0);
const NONE: mouse::Cursor = mouse::Cursor::Unavailable;

type P = <iced::Renderer as text::Renderer>::Paragraph;
type Change<T> = fn(NumberField<'static, T, (), iced::Renderer>) -> Ours<T>;
type Ours<T> = NumberField<'static, T, (), iced::Renderer>;

/// A window with a number field alone, in an application that shows each
/// number it is sent, or keeps its own (`deaf`); under `window_scale` where
/// `scaled`.
struct App<T> {
    window: Window<'static>,
    r: ResolvedTheme,
    range: RangeInclusive<T>,
    change: Change<T>,
    value: T,
    sent: Rc<RefCell<Vec<T>>>,
    deaf: bool,
    scaled: bool,
    start: Instant,
}

impl<T> App<T>
where
    T: FieldNumber + Debug + 'static,
{
    fn new(
        r: &ResolvedTheme,
        value: T,
        range: RangeInclusive<T>,
        change: Change<T>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let sent = Rc::new(RefCell::new(Vec::new()));
        let element = element(r, value, range.clone(), change, &sent)?;
        Ok(Self {
            window: Window::new(element, SIZE)?,
            r: r.clone(),
            range,
            change,
            value,
            sent,
            deaf: false,
            scaled: false,
            start: Instant::now() + Duration::from_secs(1),
        })
    }

    /// The same, the field under `window_scale` at scale 1.
    fn scaled(
        r: &ResolvedTheme,
        value: T,
        range: RangeInclusive<T>,
        change: Change<T>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut app = Self::new(r, value, range, change)?;
        app.scaled = true;
        app.window = Window::new(app.view()?, SIZE)?;
        Ok(app)
    }

    fn view(&self) -> Result<El<'static>, Box<dyn std::error::Error>> {
        let element = element(
            &self.r,
            self.value,
            self.range.clone(),
            self.change,
            &self.sent,
        )?;
        Ok(if self.scaled {
            crate::widgets::window_scale_ruled(Some(1.0), self.r.layout.raster_rule, element)
        } else {
            element
        })
    }

    /// The view made again, as iced makes it after a message.
    fn rebuild(&mut self) -> TestResult {
        let element = self.view()?;
        self.window.rebuild(element);
        Ok(())
    }

    fn event(
        &mut self,
        event: Event,
        cursor: mouse::Cursor,
    ) -> Result<Handled, Box<dyn std::error::Error>> {
        let handled = self.window.event(event, cursor);
        assert!(handled.published <= 1, "{} messages", handled.published);
        if handled.published > 0 {
            let last = self.sent.borrow().last().cloned();
            if let Some(last) = last.filter(|_| !self.deaf) {
                self.value = last;
            }
            self.rebuild()?;
        } else if handled.layout_invalid {
            self.window.relayout();
        }
        Ok(handled)
    }

    /// The frame `ms` ms in.
    fn at(
        &mut self,
        ms: u64,
        cursor: mouse::Cursor,
    ) -> Result<Handled, Box<dyn std::error::Error>> {
        let now = self.start + Duration::from_millis(ms);
        self.event(Event::Window(window::Event::RedrawRequested(now)), cursor)
    }

    fn key(&mut self, named: Named) -> Result<Handled, Box<dyn std::error::Error>> {
        self.event(key_event(Key::Named(named), None, false), NONE)
    }

    fn ctrl(&mut self, on: bool) -> TestResult {
        let modifiers = if on {
            Modifiers::COMMAND
        } else {
            Modifiers::default()
        };
        let event = Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers));
        self.event(event, NONE).map(|_| ())
    }

    fn typed(&mut self, text: &str) -> TestResult {
        for c in text.chars() {
            let c = c.to_string();
            let key = Key::Character(c.as_str().into());
            let _ = self.event(key_event(key, Some(&c), false), NONE)?;
        }
        Ok(())
    }

    /// Every character of the field taken out, as Ctrl+A and Backspace do.
    fn cleared(&mut self) -> TestResult {
        self.window.operate(&mut focusable::focus(ID.into()));
        self.window.operate(&mut select_all_of(ID.into()));
        let _ = self.key(Named::Backspace)?;
        Ok(())
    }

    fn wheel(&mut self, delta: mouse::ScrollDelta) -> Result<Handled, Box<dyn std::error::Error>> {
        let over = mouse::Cursor::Available(self.bounds().center());
        self.event(Event::Mouse(mouse::Event::WheelScrolled { delta }), over)
    }

    /// A wheel's `parts` of a notch's 120.
    fn parts(&mut self, parts: f32) -> Result<Handled, Box<dyn std::error::Error>> {
        self.wheel(mouse::ScrollDelta::Lines {
            x: 0.0,
            y: parts / 120.0,
        })
    }

    fn sent(&self) -> Vec<T> {
        self.sent.borrow().clone()
    }

    fn bounds(&self) -> Rectangle {
        self.window.node.bounds()
    }

    fn arrows(&self) -> [Rectangle; 2] {
        StepColumn::of(&self.r)
            .unwrap_or_else(|| StepColumn::in_field(0.0, 0.0, false))
            .buttons(self.bounds())
    }

    /// The text the field shows, and whether all of it is selected.
    fn shown(&mut self) -> (String, bool) {
        let mut read = Read::default();
        self.window.operate(&mut read);
        (read.text, read.selected)
    }

    fn focused(&mut self) -> bool {
        self.window.focused() == Some(ID.into())
    }
}

/// Reads the one text input's text, and whether it is all selected.
#[derive(Default)]
struct Read {
    text: String,
    selected: bool,
}

impl Operation for Read {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text_input(&mut self, _: Option<&widget::Id>, _: Rectangle, state: &mut dyn Text) {
        state.text().clone_into(&mut self.text);
    }

    fn custom(&mut self, _: Option<&widget::Id>, _: Rectangle, state: &mut dyn std::any::Any) {
        if let Some(place) = state.downcast_ref::<crate::widgets::text_field::CaretPlace>() {
            self.selected = matches!(place.now, cursor::State::Selection { start: 0, end }
                if end == self.text.chars().count());
        }
    }
}

fn element<T>(
    r: &ResolvedTheme,
    value: T,
    range: RangeInclusive<T>,
    change: Change<T>,
    sent: &Rc<RefCell<Vec<T>>>,
) -> Result<El<'static>, Box<dyn std::error::Error>>
where
    T: FieldNumber + 'static,
{
    let sent = Rc::clone(sent);
    let field = NumberField::new(r, value, range, move |value| sent.borrow_mut().push(value))?;
    Ok(change(field.id(ID)).into())
}

fn over(at: Rectangle) -> mouse::Cursor {
    mouse::Cursor::Available(at.center())
}

fn press() -> Event {
    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
}

fn release() -> Event {
    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
}

/// kde-breeze without what `patch` unsets.
fn without(change: impl Fn(&mut ResolvedTheme)) -> ResolvedTheme {
    let mut r = kde();
    change(&mut r);
    r
}

/// kde-breeze in a font of `points`.
fn at_points(points: f32) -> ResolvedTheme {
    let mut system = SystemOverrides::default();
    let points = Some(FontSize::Pt(points));
    system.ui_font = Some(OsFont::new(None, points, None, None, None));
    native_theme::Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(system)
        .resolve(&ThemeContext::light())
}

/// K174: 31, 32 and 38 high at 9, 10 and 13.5 pt; as wide as the wider end
/// of the range with a space, and 34 beside it (K161: 60 for "100 " 26
/// wide); the width it is given, where it is given one.
#[test]
fn it_is_as_large_as_breeze_s() -> TestResult {
    let text = |r: &ResolvedTheme, content: &str| -> Result<f32, Box<dyn std::error::Error>> {
        let window = Window::new(
            iced_widget::text(content.to_owned())
                .size(r.input.text(WidgetState::NONE).size_px)
                .into(),
            Size::new(1000.0, 100.0),
        )?;
        Ok(window.node.bounds().width)
    };
    for (points, height) in [(9.0, 31.0), (10.0, 32.0), (13.5, 38.0)] {
        let r = at_points(points);
        let app = App::new(&r, 5, 0..=100, |field| field)?;
        let wide = text(&r, "100 ")?.round() + 34.0;
        assert_eq!(app.bounds().size(), Size::new(wide, height), "{points} pt");
        let two = App::new(&r, 5.0_f64, 0.0..=100.0, |field| field.decimals(2))?;
        let wide = text(&r, "100.00 ")?.round() + 34.0;
        assert_eq!(two.bounds().size(), Size::new(wide, height), "{points} pt");
    }
    let r = kde();
    let fixed = App::new(&r, 5, 0..=100, |field| field.width(84.0))?;
    assert_eq!(fixed.bounds().size(), Size::new(84.0, 32.0));
    let filled = App::new(&r, 5, 0..=100, |field| field.width(Length::Fill))?;
    assert_eq!(filled.bounds().width, SIZE.width);
    // Where the theme states no `input.interaction`, `iced_aw`'s 127.
    let mut own = kde();
    own.input.interaction = None;
    let app = App::new(&own, 5, 0..=100, |field| field)?;
    assert_eq!(app.bounds().width, 127.0);
    Ok(())
}

/// K253: a `QLineEdit` and a `QSpinBox` are max(font height, 14) + 14
/// high: 28 at 7 pt, whose font height is 13, and 29 at 8 pt, 15; the
/// field and a text field in the theme's text as tall.
#[test]
fn it_is_as_high_as_breeze_s_at_7_and_8_pt() -> TestResult {
    let mut wrong = Vec::new();
    for (points, height) in [(7.0, 28.0), (8.0, 29.0)] {
        let r = at_points(points);
        let app = App::new(&r, 5, 0..=100, |field| field)?;
        let padding = crate::input_padding(&r)?;
        let field: El<'_> = TextField::new(&r, "", "41")?
            .in_theme_text(&r, padding)
            .on_input(|_| ())
            .into();
        let field = Window::new(field, SIZE)?.node.bounds().height;
        let ours = app.bounds().height;
        if (ours, field) != (height, height) {
            wrong.push((points, ours, field, height));
        }
    }
    assert!(
        wrong.is_empty(),
        "(pt, number field, text field, K253): {wrong:?}"
    );
    Ok(())
}

/// The field is a text field's, pixel for pixel, at every size and scale:
/// its line, its ground and its text's row, left of the arrows.
#[test]
fn its_field_and_text_are_a_text_field_s() -> TestResult {
    for size in [12.0_f32, 40.0 / 3.0, 18.0] {
        let r = fira_theme(size);
        for scale in SCALES {
            let sent = Rc::default();
            let ours = element(&r, 41, 0..=100, |f| f.font(FIRA).width(120.0), &sent)?;
            let padding = crate::input_padding(&r)?;
            let field: El<'_> = TextField::new(&r, "", "41")?
                .in_theme_text(&r, padding)
                .on_input(|_| ())
                .font(FIRA)
                .width(120.0)
                .into();
            let mut shots = Vec::new();
            for element in [ours, field] {
                let padded = iced_widget::container(element).padding(Padding::new(10.0));
                let mut window = Window::new(window_scale(Some(scale), padded), SIZE)?;
                let _ = window.redraw_at(Instant::now());
                let shot = window.shot(scale);
                shots.push(
                    (0..(60.0 * scale) as u32)
                        .flat_map(|y| (0..(100.0 * scale) as u32).map(move |x| (x, y)))
                        .map(|(x, y)| window.pixel(&shot, scale, x, y))
                        .collect::<Vec<_>>(),
                );
            }
            let [ours, theirs] = shots.as_slice() else {
                return Err("not two fields".into());
            };
            assert!(ours == theirs, "{size} px at {scale}");
            assert!(ours.iter().flatten().any(|p| p[0] < 100), "no ink");
        }
    }
    Ok(())
}

/// K161, K46: up over down in the theme's column, each arrow centred in its
/// button in its state's colour: at rest, under the pointer alone, pressed
/// the same, and at the range's end disabled under the pointer too.
#[test]
fn the_arrows_stand_in_the_column_in_their_colours() -> TestResult {
    let r = kde();
    let colors = crate::widgets::steps::StepColors::of(&r);
    let [rest, hovered, disabled] = [colors.enabled, colors.hovered, colors.disabled]
        .map(|c| c.ok_or("kde-breeze states the arrow's colour"));
    let (rest, hovered, disabled) = (rest?, hovered?, disabled?);
    // The arrows as Qt's pen lays them, where the scale is stated.
    let mut app = App::scaled(&r, 99, 0..=100, |field| field.width(84.0))?;
    let [up, down] = app.arrows();
    assert_eq!(
        up,
        Rectangle::new(Point::new(62.0, 6.0), Size::new(20.0, 10.0))
    );
    assert_eq!(
        down,
        Rectangle::new(Point::new(62.0, 16.0), Size::new(20.0, 10.0))
    );

    let seen =
        |app: &mut App<i32>, ms, cursor| -> Result<[[f32; 3]; 2], Box<dyn std::error::Error>> {
            let _ = app.at(ms, cursor)?;
            let _ = app.at(ms + 200, cursor)?;
            let shot = app.window.shot(1.0);
            let [up, down] = [up, down].map(|button| {
                let mut strongest = ([255.0; 3], 0.0_f32);
                for x in button.x as u32..(button.x + button.width) as u32 {
                    for y in button.y as u32..(button.y + button.height) as u32 {
                        if let Some(p) = app.window.pixel(&shot, 1.0, x, y) {
                            let p = p.map(f32::from);
                            let ink = p.iter().map(|c| 255.0 - c).sum::<f32>();
                            if ink > strongest.1 {
                                strongest = (p, ink);
                            }
                        }
                    }
                }
                strongest.0
            });
            Ok([up, down])
        };
    let are = |got: [[f32; 3]; 2], want: [Color; 2], what: &str| {
        for (got, want) in got.into_iter().zip(want) {
            assert!(
                near(Some(got.map(|c| c as u8)), want, 4.0),
                "{what}: {got:?}, expected {want:?}"
            );
        }
    };
    are(seen(&mut app, 0, NONE)?, [rest, rest], "at rest");
    are(seen(&mut app, 500, over(up))?, [hovered, rest], "over up");
    are(
        seen(&mut app, 1000, over(down))?,
        [rest, hovered],
        "over down",
    );
    let _ = app.event(press(), over(up))?;
    assert_eq!(app.sent(), [100]);
    are(
        seen(&mut app, 1500, over(up))?,
        [disabled, rest],
        "up at the greatest",
    );
    let _ = app.event(release(), over(up))?;
    Ok(())
}

/// The field's line fades as a text field's does (K194).
#[test]
fn the_focus_fade_starts_from_the_hovered_line() -> TestResult {
    let r = lined(|patch, state, part| patch.input(InputRule::new().states(state).field(part)));
    let sent = Rc::default();
    let field = element(&r, 5, 0..=10, |field| field.width(120.0), &sent)?;
    assert_focus_fades_from_the_hovered_line(field, SIZE, (0, 16), Point::new(40.0, 16.0), ID)
}

/// K243: a press on an arrow steps at once, gives the focus and selects the
/// number; held, it steps again after 500 ms and then every 150, on the
/// frames' clock, until it is let go of.
#[test]
fn a_held_arrow_steps_at_0_500_650_and_800() -> TestResult {
    let r = kde();
    let mut app = App::new(&r, 5, 0..=100, |field| field)?;
    let up = over(app.arrows()[0]);
    let _ = app.at(0, up)?;
    let pressed = app.event(press(), up)?;
    assert!(pressed.captured && pressed.redraw);
    assert_eq!(app.sent(), [6]);
    assert!(app.focused());
    assert_eq!(app.shown(), ("6".into(), true));
    for (ms, last) in [
        (0, 6),
        (499, 6),
        (500, 7),
        (649, 7),
        (650, 8),
        (799, 8),
        (800, 9),
    ] {
        let _ = app.at(ms, up)?;
        assert_eq!(app.value, last, "at {ms} ms");
        assert_eq!(app.shown(), (last.to_string(), true));
    }
    // A late frame makes one step, not those it missed.
    let _ = app.at(2000, up)?;
    assert_eq!(app.value, 10);
    let _ = app.at(2100, up)?;
    assert_eq!(app.value, 10);
    let _ = app.event(release(), up)?;
    let _ = app.at(4000, up)?;
    assert_eq!(app.sent(), [6, 7, 8, 9, 10]);
    Ok(())
}

/// Where the theme leaves either time unstated a press is one step.
#[test]
fn without_its_times_an_arrow_steps_once() -> TestResult {
    for r in [
        without(|r| r.timings.spin_repeat_delay_ms = None),
        without(|r| r.timings.spin_repeat_interval_ms = None),
    ] {
        let mut app = App::new(&r, 5, 0..=100, |field| field)?;
        let down = over(app.arrows()[1]);
        let _ = app.event(press(), down)?;
        for ms in [0, 500, 650, 5000] {
            let _ = app.at(ms, down)?;
        }
        assert_eq!(app.sent(), [4]);
    }
    Ok(())
}

/// A held arrow stops for good where the pointer leaves it, the window
/// loses the focus or the range ends; onto the other arrow it steps that
/// way at once, with a new wait.
#[test]
fn a_held_arrow_stops_where_it_is_left() -> TestResult {
    let r = kde();
    let ends: [fn(&mut App<i32>, mouse::Cursor) -> TestResult; 2] = [
        |app, _| {
            let away = Event::Mouse(mouse::Event::CursorMoved {
                position: Point::new(10.0, 10.0),
            });
            app.event(away, mouse::Cursor::Available(Point::new(10.0, 10.0)))
                .map(|_| ())
        },
        |app, up| {
            app.event(Event::Window(window::Event::Unfocused), up)
                .map(|_| ())
        },
    ];
    for end in ends {
        let mut app = App::new(&r, 5, 0..=100, |field| field)?;
        let up = over(app.arrows()[0]);
        let _ = app.event(press(), up)?;
        let _ = app.at(0, up)?;
        end(&mut app, up)?;
        for ms in [100, 500, 1000, 2000] {
            let _ = app.at(ms, up)?;
        }
        assert_eq!(app.sent(), [6]);
    }

    let mut app = App::new(&r, 99, 0..=100, |field| field)?;
    let [up, down] = app.arrows().map(over);
    let _ = app.event(press(), up)?;
    for ms in [0, 500, 650] {
        let _ = app.at(ms, up)?;
    }
    assert_eq!(app.sent(), [100]);

    let mut app = App::new(&r, 50, 0..=100, |field| field)?;
    let _ = app.event(press(), up)?;
    let _ = app.at(0, up)?;
    let crossed = Event::Mouse(mouse::Event::CursorMoved {
        position: Point::ORIGIN,
    });
    let _ = app.event(crossed, down)?;
    assert_eq!(app.sent(), [51, 50]);
    for (ms, last) in [(400, 50), (899, 50), (900, 49)] {
        let _ = app.at(ms, down)?;
        assert_eq!(app.value, last, "at {ms} ms");
    }
    Ok(())
}

/// A press on an arrow that cannot step gives the focus, and goes on to
/// what is round the field.
#[test]
fn an_arrow_at_the_range_s_end_gives_the_focus_alone() -> TestResult {
    let r = kde();
    let mut app = App::new(&r, 100, 0..=100, |field| field)?;
    let up = over(app.arrows()[0]);
    let handled = app.event(press(), up)?;
    assert!(!handled.captured);
    assert!(app.focused());
    assert_eq!(app.shown(), ("100".into(), false));
    assert!(app.sent().is_empty());
    Ok(())
}

/// Up and Down step by one, Page Up and Page Down by ten, and Control makes
/// the first two ten; each repeat of the keyboard steps, no clock of the
/// field's; the keys are the field's at the range's end too.
#[test]
fn keys_step_one_and_ten() -> TestResult {
    let r = kde();
    let mut app = App::new(&r, 50, 0..=100, |field| field)?;
    assert!(!app.key(Named::ArrowUp)?.captured, "without the focus");
    app.window.focus(ID);
    let mut want = Vec::new();
    for (key, value) in [
        (Named::ArrowUp, 51),
        (Named::ArrowDown, 50),
        (Named::PageUp, 60),
        (Named::PageDown, 50),
    ] {
        assert!(app.key(key)?.captured);
        want.push(value);
        assert_eq!(app.sent(), want);
        assert_eq!(app.shown(), (value.to_string(), true));
    }
    for (key, value) in [
        (Named::ArrowUp, 60),
        (Named::PageUp, 70),
        (Named::ArrowDown, 60),
    ] {
        let _ = app.event(
            held_key(Key::Named(key), None, false, Modifiers::COMMAND),
            NONE,
        )?;
        assert_eq!(app.value, value, "{key:?}");
    }
    for _ in 0..3 {
        let _ = app.event(key_event(Key::Named(Named::ArrowUp), None, true), NONE)?;
    }
    assert_eq!(app.value, 63);
    for ms in [0, 500, 650, 800] {
        let _ = app.at(ms, NONE)?;
    }
    assert_eq!(app.value, 63, "a held key is the keyboard's to repeat");
    for value in [73, 83, 93, 100, 100] {
        assert!(app.key(Named::PageUp)?.captured);
        assert_eq!(app.value, value);
    }
    Ok(())
}

/// With Num Lock on the keypad's 8 is typed, not a step up.
#[test]
fn the_keypad_s_eight_is_typed() -> TestResult {
    let r = kde();
    let mut app = App::new(&r, 5, 0..=100, |field| field)?;
    app.window.focus(ID);
    let mut event = key_event(Key::Named(Named::ArrowUp), Some("8"), false);
    if let Event::Keyboard(keyboard::Event::KeyPressed { modified_key, .. }) = &mut event {
        *modified_key = Key::Character("8".into());
    }
    let _ = app.event(event, NONE)?;
    assert_eq!(app.sent(), [8]);
    Ok(())
}

/// K243: a wheel's parts are summed until they make a notch; each notch
/// steps; each event, a part of a notch too, selects the number and takes
/// what was typed; the wheel gives the focus and is the field's at the
/// range's end too.
#[test]
fn the_wheel_s_parts_make_a_step() -> TestResult {
    let r = kde();
    let mut app = App::scaled(&r, 5, 0..=10, |field| field)?;
    for i in 1..=8 {
        assert!(app.parts(15.0)?.captured);
        assert_eq!(app.sent().len(), usize::from(i == 8), "event {i}");
        assert!(app.focused());
        let want = if i == 8 { "6" } else { "5" };
        assert_eq!(app.shown(), (want.into(), true), "event {i}");
    }
    let mut app = App::scaled(&r, 20, 10..=90, |field| field)?;
    app.cleared()?;
    app.typed("5")?;
    let _ = app.parts(15.0)?;
    assert_eq!(app.shown(), ("20".into(), true));
    assert!(app.sent().is_empty());
    let mut app = App::new(&r, 5, 0..=10, |field| field)?;
    for parts in [60.0, -60.0, 60.0, 60.0] {
        let _ = app.parts(parts)?;
    }
    assert_eq!(app.sent(), [6]);
    for (notches, value) in [(3.0, 9), (3.0, 10), (1.0, 10), (-1.5, 9), (-0.5, 8)] {
        assert!(app.parts(120.0 * notches)?.captured);
        assert_eq!(app.value, value, "{notches}");
    }
    let mut far = App::new(&r, 50, 0..=100, |field| field)?;
    far.ctrl(true)?;
    let _ = far.parts(120.0)?;
    assert_eq!(far.value, 60);
    let _ = far.event(press(), over(far.arrows()[1]))?;
    assert_eq!(far.value, 50);
    let sideways = far.wheel(mouse::ScrollDelta::Lines { x: 3.0, y: 0.0 })?;
    assert!(sideways.captured);
    assert_eq!(far.value, 50);
    Ok(())
}

/// Ten logical pixels of a touchpad are a notch at every window's scale.
#[test]
fn a_touchpad_s_pixels_step_by_the_window_s_scale() -> TestResult {
    let r = kde();
    for scale in SCALES {
        let sent = Rc::default();
        let field = element(&r, 5, 0..=100, |field| field, &sent)?;
        let mut window = Window::new(window_scale(Some(scale), field), SIZE)?;
        let over = over(window.node.bounds());
        for i in 1..=10 {
            let delta = mouse::ScrollDelta::Pixels { x: 0.0, y: scale };
            let _ = window.event(Event::Mouse(mouse::Event::WheelScrolled { delta }), over);
            assert_eq!(sent.borrow().len(), usize::from(i == 10), "{scale}: {i}");
        }
    }
    Ok(())
}

/// A disabled field passes the wheel and a press on and takes no key; one
/// whose theme does not say the wheel steps passes the wheel on too.
#[test]
fn a_disabled_field_hands_the_wheel_on() -> TestResult {
    let r = kde();
    let mut app = App::new(&r, 5, 0..=10, |field| field.enabled(false))?;
    assert!(!app.parts(120.0)?.captured);
    let up = over(app.arrows()[0]);
    let text = mouse::Cursor::Available(Point::new(12.0, 16.0));
    for at in [up, text] {
        assert!(!app.event(press(), at)?.captured);
    }
    let _ = app.key(Named::ArrowUp)?;
    assert!(app.sent().is_empty() && !app.focused());
    for wheel in [None, Some(false)] {
        let r = without(|r| r.input.wheel_steps = wheel);
        let mut app = App::new(&r, 5, 0..=10, |field| field)?;
        assert!(!app.parts(120.0)?.captured);
        assert!(app.sent().is_empty() && !app.focused());
    }
    Ok(())
}

/// Without a `window_scale` round the view, which would take the focus from
/// another widget, the wheel steps the field and gives it no focus.
#[test]
fn the_wheel_gives_the_focus_under_window_scale_alone() -> TestResult {
    let r = kde();
    let mut app = App::new(&r, 5, 0..=10, |field| field)?;
    assert!(app.parts(120.0)?.captured);
    assert_eq!(app.sent(), [6]);
    assert!(!app.focused());
    let mut app = App::scaled(&r, 5, 0..=10, |field| field)?;
    assert!(app.parts(120.0)?.captured);
    assert_eq!(app.sent(), [6]);
    assert!(app.focused());
    Ok(())
}

/// A focus the wheel gives is the pointer's, after a key too: its ring shows
/// at once, and one for keyboard focus alone does not.
#[test]
fn the_wheel_s_focus_is_the_pointer_s() -> TestResult {
    let mut app = App::scaled(&kde(), 5, 0..=10, |field| field)?;
    let _ = app.key(Named::Tab)?;
    let _ = app.parts(15.0)?;
    let focus = state_of::<crate::focus_ring::Focus>(&app.window.tree).ok_or("no ring")?;
    assert!(focus.field && !focus.by_key);
    Ok(())
}

/// A focus the wheel gives takes another field's, under `window_scale`.
#[test]
fn the_wheel_takes_the_focus_from_another_field() -> TestResult {
    let r = kde();
    let sent = Rc::default();
    let field = element(&r, 5, 0..=100, |field| field, &sent)?;
    let other: El<'_> = TextField::new(&r, "", "other")?
        .on_input(|_| ())
        .id("other")
        .into();
    let column = iced_widget::column![other, field];
    let mut window = Window::new(window_scale(Some(1.0), column), Size::new(160.0, 100.0))?;
    window.focus("other");
    let at = Layout::new(&window.node)
        .children()
        .nth(1)
        .ok_or("no field")?
        .bounds();
    let delta = mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 };
    let _ = window.event(
        Event::Mouse(mouse::Event::WheelScrolled { delta }),
        over(at),
    );
    assert_eq!(*sent.borrow(), [6]);
    struct Held(Vec<bool>);
    impl Operation for Held {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn focusable(&mut self, _: Option<&widget::Id>, _: Rectangle, state: &mut dyn Focusable) {
            self.0.push(state.is_focused());
        }
    }
    let mut held = Held(Vec::new());
    window.operate(&mut held);
    assert_eq!(held.0, [false, true]);
    Ok(())
}

/// Typing is checked as Qt's validator checks it: what no further typing
/// makes a number of the range is refused, the field keeping its text; a
/// number of the range is sent as soon as it is typed; what further typing
/// can still make one stays and sends nothing. Enter puts the last number
/// back for that, selects the number and goes on to the window.
#[test]
fn typing_sends_numbers_and_keeps_the_rest() -> TestResult {
    let r = kde();
    for (typed, shown, live, taken) in [
        ("42", "42", vec![42], "42"),
        ("-", "", vec![], "20"),
        ("-7", "7", vec![], "20"),
        ("1x", "1", vec![], "20"),
        ("", "", vec![], "20"),
        ("500", "50", vec![50], "50"),
        ("5", "5", vec![], "20"),
        ("012", "012", vec![12], "12"),
        ("1e1", "11", vec![11], "11"),
        ("+5", "+5", vec![], "20"),
        ("+50", "+50", vec![50], "50"),
        (" 42 ", "42", vec![42], "42"),
        ("inf", "", vec![], "20"),
        ("4.5", "45", vec![45], "45"),
    ] {
        let mut app = App::new(&r, 20, 10..=90, |field| field)?;
        app.cleared()?;
        app.typed(typed)?;
        assert_eq!(app.sent(), live, "{typed:?} typed");
        assert_eq!(app.shown().0, shown, "{typed:?} typed");
        let before = app.value;
        let enter = app.key(Named::Enter)?;
        assert!(!enter.captured, "Enter goes on");
        assert_eq!(app.shown(), (taken.into(), true), "{typed:?} taken");
        assert_eq!(app.value.to_string(), taken);
        assert_eq!(enter.published, usize::from(before != app.value));
    }
    Ok(())
}

/// A refused letter leaves the text and its selection as they were; a `-`
/// is refused where the range has no number below zero, and a number below
/// its least is refused too.
#[test]
fn refused_text_leaves_the_field_as_it_was() -> TestResult {
    let r = kde();
    let mut app = App::new(&r, 20, 10..=90, |field| field)?;
    app.window.operate_chained(focusable::focus_next::<()>());
    assert_eq!(app.shown(), ("20".into(), true));
    app.typed("x")?;
    assert_eq!(app.shown(), ("20".into(), true));
    app.typed("3")?;
    assert_eq!(app.shown(), ("3".into(), false));
    assert!(app.sent().is_empty());

    for (least, typed, shown, sent) in [
        (0, "-3", "3", vec![3]),
        (-5, "-", "-", vec![]),
        (-5, "-3", "-3", vec![-3]),
        (-5, "-7", "-", vec![]),
    ] {
        let mut app = App::new(&r, 5, least..=10, |field| field)?;
        app.cleared()?;
        app.typed(typed)?;
        assert_eq!(app.shown().0, shown, "{typed:?} from {least}");
        assert_eq!(app.sent(), sent, "{typed:?} from {least}");
    }
    Ok(())
}

/// Leaving the field takes what was typed as Enter does: by a press
/// elsewhere, by an operation, and with the window's focus. Escape is not
/// a way out: the field passes it on and keeps the focus and the text, as
/// KDE's spin box does (kde-more.md K270: `QSpinBox` ignores Escape, the
/// value, the text and the focus stay).
#[test]
fn leaving_the_field_takes_the_number() -> TestResult {
    let r = kde();
    let mut app = App::new(&r, 20, 10..=90, |field| field)?;
    app.cleared()?;
    app.typed("7")?;
    let escape = app.key(Named::Escape)?;
    assert!(!escape.captured, "Escape passed on");
    assert_eq!(app.value, 20, "Escape takes nothing");
    assert_eq!(app.shown().0, "7", "Escape keeps the text");
    app.typed("5")?;
    assert_eq!(app.shown().0, "75", "Escape keeps the focus");
    type Leave = fn(&mut App<i32>) -> TestResult;
    let ways: [(&str, Leave); 3] = [
        ("a press elsewhere", |app| {
            let away = mouse::Cursor::Available(Point::new(150.0, 55.0));
            app.event(press(), away).map(|_| ())
        }),
        ("an operation", |app| {
            app.window.operate(&mut focusable::unfocus::<()>());
            app.at(0, NONE).map(|_| ())
        }),
        ("the window", |app| {
            app.event(Event::Window(window::Event::Unfocused), NONE)
                .map(|_| ())
        }),
    ];
    for (what, leave) in ways {
        for (typed, value) in [("7", 20), ("", 20), ("45", 45)] {
            let mut app = App::new(&r, 20, 10..=90, |field| field)?;
            app.cleared()?;
            app.typed(typed)?;
            assert_eq!(app.shown().0, typed, "{what}");
            leave(&mut app)?;
            assert_eq!(app.value, value, "{what}, {typed}");
            assert_eq!(app.shown().0, value.to_string(), "{what}, {typed}");
        }
    }
    Ok(())
}

/// kde-more.md K336 (M58), Qt Widgets' `QSpinBox`: "4x" typed shows "4",
/// the x refused; an emptied field keeps its empty text through Escape, and
/// the focus lost gives the number back, nothing sent.
#[test]
fn an_emptied_field_gives_the_number_back_as_qspinbox() -> TestResult {
    let r = kde();
    let mut app = App::new(&r, 5, 0..=100, |field| field)?;
    app.cleared()?;
    app.typed("4x")?;
    assert_eq!(app.shown().0, "4");
    let mut app = App::new(&r, 5, 0..=100, |field| field)?;
    app.cleared()?;
    let escape = app.key(Named::Escape)?;
    assert!(!escape.captured, "Escape passed on");
    assert_eq!(app.shown().0, "", "Escape keeps the empty text");
    app.window.operate(&mut focusable::unfocus::<()>());
    let _ = app.at(0, NONE)?;
    assert_eq!(app.shown().0, "5", "the focus lost");
    assert!(app.sent().is_empty(), "nothing sent: {:?}", app.sent());
    Ok(())
}

/// What was typed stays shown while the view is made again with the same
/// number, and goes where the application shows another, or keeps its own
/// against the one sent.
#[test]
fn the_application_s_number_wins_over_the_typed_one() -> TestResult {
    let r = kde();
    let mut app = App::new(&r, 20, 10..=90, |field| field)?;
    app.cleared()?;
    app.typed("5")?;
    app.rebuild()?;
    assert_eq!(app.shown().0, "5");
    app.value = 30;
    app.rebuild()?;
    assert_eq!(app.shown().0, "30");

    let mut app = App::new(&r, 20, 0..=90, |field| field)?;
    app.deaf = true;
    app.cleared()?;
    app.typed("5")?;
    assert_eq!(app.sent(), [5]);
    assert_eq!(app.shown().0, "20");
    Ok(())
}

/// A step after text that was typed starts from its number; after text that
/// is no number of the range yet the last number comes back and no step is
/// made, as Qt does.
#[test]
fn a_step_takes_what_was_typed() -> TestResult {
    let r = kde();
    for (typed, value) in [("42", 43), ("x", 20), ("500", 51), ("5", 20)] {
        let mut app = App::new(&r, 20, 10..=90, |field| field)?;
        app.cleared()?;
        app.typed(typed)?;
        let _ = app.key(Named::ArrowUp)?;
        assert_eq!(app.value, value, "{typed}");
        assert_eq!(app.shown(), (value.to_string(), true));
    }
    Ok(())
}

/// With decimals a step is rounded to them, and a digit typed past them is
/// refused, as Qt's validator does.
#[test]
fn decimals_are_kept() -> TestResult {
    let r = kde();
    let field: Change<f64> = |field| field.step(0.1).decimals(1);
    let mut app = App::new(&r, 0.3, 0.0..=1.0, field)?;
    assert_eq!(app.shown().0, "0.3");
    app.window.focus(ID);
    for want in [0.2, 0.1, 0.0] {
        let _ = app.key(Named::ArrowDown)?;
        assert_eq!(app.value, want);
    }
    assert_eq!(app.shown().0, "0.0");
    app.cleared()?;
    app.typed("0.26")?;
    assert_eq!(app.value, 0.2);
    assert_eq!(app.shown().0, "0.2");
    let _ = app.key(Named::Enter)?;
    assert_eq!(app.shown().0, "0.2");
    Ok(())
}

/// A decimal separator the application gives is shown and read; the point
/// is then refused.
#[test]
fn the_application_s_decimal_separator_is_shown_and_read() -> TestResult {
    let r = kde();
    let field: Change<f64> = |field| field.step(0.1).decimals(2).decimal_separator(',');
    let mut app = App::new(&r, 0.3, 0.0..=1.0, field)?;
    assert_eq!(app.shown().0, "0,30");
    app.window.focus(ID);
    let _ = app.key(Named::ArrowDown)?;
    assert_eq!(app.shown(), ("0,20".into(), true));
    app.cleared()?;
    app.typed("0.")?;
    assert_eq!(app.shown().0, "0");
    app.cleared()?;
    app.typed("0,45")?;
    assert_eq!(app.shown().0, "0,45");
    assert_eq!(app.value, 0.45);
    let _ = app.key(Named::Enter)?;
    assert_eq!(app.shown(), ("0,45".into(), true));
    Ok(())
}

/// The decimal separator typed just before the separator steps over it,
/// the caret then after it; white space typed at the ends is dropped.
#[test]
fn the_separator_typed_on_the_separator_steps_over_it() -> TestResult {
    let r = kde();
    let field: Change<f64> = |field| field.step(0.1).decimals(3).decimal_separator(',');
    let mut app = App::new(&r, 0.3, 0.0..=1.0, field)?;
    app.cleared()?;
    app.typed("0,45")?;
    for _ in 0..3 {
        let _ = app.key(Named::ArrowLeft)?;
    }
    app.typed(",")?;
    assert_eq!(app.shown().0, "0,45");
    app.typed("1")?;
    assert_eq!(app.shown().0, "0,145");
    assert_eq!(app.value, 0.145);
    app.typed(" ")?;
    assert_eq!(app.shown().0, "0,145");
    Ok(())
}

/// The group separator, `,` unset, is read where the range reaches 1000
/// from zero and refused where it does not; the one the application gives
/// is read in its place.
#[test]
fn the_group_separator_is_read_in_a_range_of_thousands() -> TestResult {
    let r = kde();
    let mut app = App::new(&r, 20, 0..=5000, |field| field)?;
    app.cleared()?;
    app.typed("1,000")?;
    assert_eq!(app.shown().0, "1,000");
    assert_eq!(app.value, 1000);
    let _ = app.key(Named::Enter)?;
    assert_eq!(app.shown(), ("1000".into(), true));
    let mut app = App::new(&r, 20, 0..=999, |field| field)?;
    app.cleared()?;
    app.typed("1,")?;
    assert_eq!(app.shown().0, "1");
    let mut app = App::new(&r, 20, 0..=5000, |field| field.group_separator('.'))?;
    app.cleared()?;
    app.typed("2.500")?;
    assert_eq!(app.value, 2500);
    app.cleared()?;
    app.typed("2,")?;
    assert_eq!(app.shown().0, "2");
    Ok(())
}

/// A separator that is a digit, a sign, `e` or `E`, and a decimal one that
/// is white space, is refused and reported: the field keeps the one it had
/// (the point and `,` unset, `,` given before), as egui's spin box does;
/// the no-break space U+00A0 and the narrow one U+202F group digits.
#[test]
fn a_separator_typed_text_could_not_be_read_with_is_refused() -> TestResult {
    let r = kde();
    let ours = || NumberField::<f64, (), iced::Renderer>::new(&r, 0.5, 0.0..=1.0, |_| ());
    let mut wrong = Vec::new();
    for c in ['0', '7', '+', '-', 'e', 'E'] {
        let field = ours()?.decimal_separator(c);
        if (field.fault(), field.separator) != (Some(NumberFieldFault::Separator(c)), '.') {
            wrong.push(format!("decimal {c:?}: {:?}", field.fault()));
        }
        let field = ours()?.group_separator(c);
        if (field.fault(), field.group) != (Some(NumberFieldFault::Separator(c)), ',') {
            wrong.push(format!("group {c:?}: {:?}", field.fault()));
        }
    }
    for c in [' ', '\u{a0}', '\u{202f}', '\t'] {
        let field = ours()?.decimal_separator(',').decimal_separator(c);
        if (field.fault(), field.separator) != (Some(NumberFieldFault::Separator(c)), ',') {
            wrong.push(format!("decimal {c:?}: {:?}", field.fault()));
        }
    }
    for c in ['\u{a0}', '\u{202f}', '.', '\''] {
        let field = ours()?.group_separator(c);
        if (field.fault(), field.group) != (None, c) {
            wrong.push(format!("group {c:?}: {:?}", field.fault()));
        }
    }
    let field = ours()?.decimal_separator(',');
    if (field.fault(), field.separator) != (None, ',') {
        wrong.push(format!("decimal ',': {:?}", field.fault()));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

/// With `,` for decimals and the no-break space U+00A0 between groups, as
/// Hungarian and French write a number, "1 000,5" is read as 1000.5, and
/// a refused separator leaves the field reading with the ones it had.
#[test]
fn a_no_break_space_groups_the_digits() -> TestResult {
    let r = kde();
    let field: Change<f64> = |field| {
        field
            .step(0.1)
            .decimals(1)
            .decimal_separator(',')
            .group_separator('\u{a0}')
    };
    // The space typed after the first digit: typed at the text's end, white
    // space is dropped.
    let grouped = |app: &mut App<f64>, digits: &str| -> TestResult {
        app.cleared()?;
        app.typed(digits)?;
        let _ = app.key(Named::Home)?;
        let _ = app.key(Named::ArrowRight)?;
        app.typed("\u{a0}")
    };
    let mut app = App::new(&r, 2.0, 0.0..=5000.0, field)?;
    assert_eq!(app.shown().0, "2,0");
    grouped(&mut app, "1000,5")?;
    assert_eq!(app.shown().0, "1\u{a0}000,5");
    assert_eq!(app.value, 1000.5);
    let field: Change<f64> = |field| {
        field
            .step(0.1)
            .decimals(1)
            .decimal_separator(',')
            .group_separator('\u{a0}')
            .decimal_separator('e')
            .group_separator('-')
    };
    let mut app = App::new(&r, 2.0, 0.0..=5000.0, field)?;
    assert_eq!(app.shown().0, "2,0");
    grouped(&mut app, "2500,5")?;
    assert_eq!(app.shown().0, "2\u{a0}500,5");
    assert_eq!(app.value, 2500.5);
    Ok(())
}

/// A focus from another widget, Tab's, selects the number; a press in the
/// text does not.
#[test]
fn tab_selects_the_number() -> TestResult {
    let r = kde();
    let mut app = App::new(&r, 42, 0..=100, |field| field)?;
    app.window.operate_chained(focusable::focus_next::<()>());
    assert_eq!(app.shown(), ("42".into(), true));
    let mut app = App::new(&r, 42, 0..=100, |field| field)?;
    let _ = app.event(press(), mouse::Cursor::Available(Point::new(12.0, 16.0)))?;
    assert!(app.focused());
    assert!(!app.shown().1);
    Ok(())
}

/// K246: from right to left the column stands at the left edge and the
/// number at the left of the room that is left for it.
#[test]
fn from_right_to_left_the_column_stands_at_the_left() -> TestResult {
    let ltr = kde();
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let mut app = App::new(&r, 50, 0..=100, |field| field)?;
    let same = App::new(&ltr, 50, 0..=100, |field| field)?;
    assert_eq!(app.bounds(), same.bounds());
    let [up, down] = app.arrows();
    assert_eq!(up.position(), Point::new(2.0, 6.0));
    let text = Layout::new(&app.window.node)
        .children()
        .next()
        .and_then(|field| field.children().next())
        .ok_or("no text")?
        .bounds();
    assert_eq!(text.x, 22.0);
    let _ = app.at(0, NONE)?;
    let shot = app.window.shot(1.0);
    let ground = app.window.pixel(&shot, 1.0, 23, 5);
    let first = (22..60)
        .find(|x| (6..26).any(|y| app.window.pixel(&shot, 1.0, *x, y) != ground))
        .ok_or("no number")?;
    assert!(first <= 24, "the number starts at {first}");
    let _ = app.event(press(), over(down))?;
    assert_eq!(app.sent(), [49]);
    Ok(())
}

/// A number longer than the field is cut where the column starts.
#[test]
fn a_long_number_ends_at_the_column() -> TestResult {
    let r = kde();
    let column = |value: i64| -> Result<Vec<Option<[u8; 3]>>, Box<dyn std::error::Error>> {
        let mut app = App::new(&r, value, 0..=i64::MAX, |field| field.width(80.0))?;
        let [up, down] = app.arrows();
        let shot = app.window.shot(1.0);
        let window = &app.window;
        Ok((up.y as u32..(down.y + down.height) as u32)
            .flat_map(|y| (up.x as u32..(up.x + up.width) as u32).map(move |x| (x, y)))
            .map(|(x, y)| window.pixel(&shot, 1.0, x, y))
            .collect())
    };
    assert!(column(5)? == column(8_888_888_888_888_888)?);
    Ok(())
}

/// A theme that states no column and no arrow has the renderer's chevrons,
/// up over down, at the field's trailing padding, which step.
#[test]
fn a_theme_without_a_column_has_chevrons() -> TestResult {
    let r = without(|r| {
        r.input.step_buttons = None;
        r.marks.arrow = None;
    });
    let mut app = App::new(&r, 5, 0..=100, |field| field.width(100.0))?;
    let _ = app.at(0, NONE)?;
    let shot = app.window.shot(1.0);
    let right = 100.0 - crate::input_padding(&r)?.right;
    for (y, sent) in [(8.0, 6), (24.0, 5)] {
        let at = Point::new(right - 2.0, y);
        let ground = app.window.pixel(&shot, 1.0, 60, 16);
        let inked = (70..right as u32).any(|x| app.window.pixel(&shot, 1.0, x, y as u32) != ground);
        assert!(inked, "no chevron at {y}");
        let _ = app.event(press(), mouse::Cursor::Available(at))?;
        let _ = app.event(release(), NONE)?;
        assert_eq!(app.value, sent);
    }
    Ok(())
}

/// Each preset gives a field that draws, and Up steps it where the preset
/// states an `input.interaction` whose spin box was read to step by it (not
/// `NsTextField`) and nothing elsewhere: a widget only the connector has
/// binds no platform key there.
#[test]
fn every_preset_has_a_number_field() -> TestResult {
    for preset in Preset::ALL {
        let r = native_theme::Theme::preset(*preset).resolve(&ThemeContext::light());
        let steps = !matches!(
            r.input.interaction,
            None | Some(native_theme::InputInteraction::NsTextField)
        );
        let mut app = App::new(&r, 5, 0..=100, |field| field)?;
        app.window.focus(ID);
        let _ = app.at(0, NONE)?;
        let _ = app.window.shot(1.0);
        let _ = app.key(Named::ArrowUp)?;
        let want: &[i32] = if steps { &[6] } else { &[] };
        assert_eq!(app.sent(), want, "{preset:?}");
    }
    Ok(())
}

/// adwaita with nothing stated of a number field's answers and of where its
/// step buttons stand.
fn adwaita() -> ResolvedTheme {
    let mut r = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    r.input.interaction = None;
    r.input.wheel_steps = None;
    r.input.step_buttons = None;
    r.timings.spin_repeat_delay_ms = None;
    r.timings.spin_repeat_interval_ms = None;
    r
}

/// A press on the up chevron of a field 100 wide whose theme states no
/// column and no arrow, as `a_theme_without_a_column_has_chevrons` finds it.
fn up_chevron(app: &mut App<i32>) -> TestResult {
    let right = 100.0 - crate::input_padding(&app.r)?.right;
    let at = mouse::Cursor::Available(Point::new(right - 2.0, 8.0));
    let _ = app.event(press(), at)?;
    let _ = app.event(release(), NONE)?;
    Ok(())
}

/// Under no `input.interaction` an edit stands only where its text is a
/// number of the range as `FromStr` reads it (iced_aw 0.14.1
/// `src/widget/number_input.rs`, `check_value`): a letter, a digit that
/// takes the number out of the range and a space are refused, the text
/// kept; what Qt's validator would keep as unfinished is refused too.
#[test]
fn with_no_interaction_stated_an_edit_stands_where_from_str_reads_a_number_of_the_range()
-> TestResult {
    let r = adwaita();
    for (typed, shown, sent) in [
        ("42", "42", vec![4, 42]),
        ("4x", "4", vec![4]),
        ("500", "50", vec![5, 50]),
        ("+5", "5", vec![5]),
        (" 4", "4", vec![4]),
        ("1e1", "11", vec![1, 11]),
        ("inf", "", vec![]),
    ] {
        let mut app = App::new(&r, 20, 0..=90, |field| field)?;
        app.cleared()?;
        app.typed(typed)?;
        assert_eq!(app.shown().0, shown, "{typed:?} typed");
        assert_eq!(app.sent(), sent, "{typed:?} typed");
    }
    // A number below the range's least is refused, where Qt keeps it as
    // unfinished.
    let mut app = App::new(&r, 20, 10..=90, |field| field)?;
    app.cleared()?;
    app.typed("5")?;
    assert_eq!(app.shown().0, "", "5 is below 10");
    assert!(app.sent().is_empty());
    // A float reads its digits and the separator as `FromStr` does.
    let mut app = App::new(&r, 1.0_f64, 0.0..=10.0, |field| {
        field.decimal_separator(',')
    })?;
    app.cleared()?;
    app.typed("2,5")?;
    assert_eq!(app.shown().0, "2,5");
    assert_eq!(app.sent(), [2.0, 2.5]);
    app.typed(".")?;
    assert_eq!(app.shown().0, "2,5", "a `.` where the separator is `,`");
    Ok(())
}

/// Under no `input.interaction` a `-` alone stands for zero only where the
/// range holds a number below zero, and is refused elsewhere; nothing is
/// sent for it, and a step moves from zero brought into the range.
#[test]
fn with_no_interaction_stated_a_minus_stands_only_where_the_range_goes_below_zero() -> TestResult {
    let r = adwaita();
    for (least, shown, stepped) in [(-5, "-", 1), (0, "", 1), (2, "", 3)] {
        let mut app = App::new(&r, 7, least..=10, |field| field.width(100.0))?;
        app.cleared()?;
        app.typed("-")?;
        assert_eq!(app.shown().0, shown, "from {least}");
        let sent = app.sent();
        assert!(sent.is_empty(), "from {least}: {sent:?}");
        up_chevron(&mut app)?;
        assert_eq!(app.value, stepped, "a step from zero, from {least}");
    }
    let mut app = App::new(&r, 7, -5..=10, |field| field)?;
    app.cleared()?;
    app.typed("-3")?;
    assert_eq!((app.shown().0, app.sent()), ("-3".into(), vec![-3]));
    Ok(())
}

/// Under no `input.interaction` the empty text stands for zero: nothing is
/// sent, Enter and the loss of the focus leave it empty, and a step moves
/// from zero.
#[test]
fn with_no_interaction_stated_the_empty_text_stands_for_zero() -> TestResult {
    let r = adwaita();
    let mut app = App::new(&r, 7, 0..=10, |field| field.width(100.0))?;
    app.cleared()?;
    assert_eq!(app.shown().0, "");
    let enter = app.key(Named::Enter)?;
    assert!(!enter.captured, "Enter goes on");
    assert_eq!(app.shown(), (String::new(), false), "Enter takes nothing");
    app.window.operate(&mut focusable::unfocus::<()>());
    let _ = app.at(0, NONE)?;
    assert_eq!(app.shown().0, "", "the focus lost");
    assert!(app.sent().is_empty(), "nothing sent: {:?}", app.sent());
    up_chevron(&mut app)?;
    assert_eq!(app.sent(), [1], "a step from zero");
    Ok(())
}

/// Under no `input.interaction` none of Qt's spin box's selections or
/// corrections act: a focus from Tab leaves the caret, Enter selects
/// nothing and gives no number back, and the loss of the focus keeps the
/// text.
#[test]
fn with_no_interaction_stated_no_spin_box_rule_acts() -> TestResult {
    let r = adwaita();
    let mut app = App::new(&r, 42, 0..=100, |field| field)?;
    app.window.operate_chained(focusable::focus_next::<()>());
    assert!(app.focused());
    assert_eq!(app.shown(), ("42".into(), false), "Tab selects nothing");
    app.typed("1")?;
    assert_eq!(app.shown(), ("42".into(), false));
    assert_eq!(app.value, 42, "421 is beyond the range: refused");
    let mut app = App::new(&r, 42, 0..=100, |field| field)?;
    app.cleared()?;
    app.typed("05")?;
    assert_eq!(app.sent(), [0, 5]);
    let _ = app.key(Named::Enter)?;
    assert_eq!(app.shown(), ("05".into(), false), "Enter");
    let _ = app.event(Event::Window(window::Event::Unfocused), NONE)?;
    assert_eq!(app.shown().0, "05", "the window's focus lost");
    Ok(())
}

/// Under no `input.interaction` a press on an arrow steps by one with
/// Control held too, gives the field no focus, and is kept at the range's
/// end, as `iced_aw`'s `NumberInput` takes it (iced_aw 0.14.1
/// `src/widget/number_input.rs`, `update`: one step a press, the event
/// captured, its input not focused); a wheel's notch with Control steps by
/// one too, in a theme that states `input.wheel_steps` alone.
#[test]
fn with_no_interaction_stated_an_arrow_steps_by_one_and_takes_no_focus() -> TestResult {
    let mut r = adwaita();
    r.input.interaction = None;
    r.input.wheel_steps = Some(true);
    let mut app = App::new(&r, 0, 0..=100, |field| field.width(100.0))?;
    app.ctrl(true)?;
    up_chevron(&mut app)?;
    assert_eq!(app.value, 1, "Ctrl and the up chevron");
    assert!(!app.focused(), "the press gives no focus");
    let _ = app.parts(120.0)?;
    assert_eq!(app.value, 2, "Ctrl and a notch");
    let mut app = App::new(&r, 100, 0..=100, |field| field.width(100.0))?;
    let right = 100.0 - crate::input_padding(&app.r)?.right;
    let at = mouse::Cursor::Available(Point::new(right - 2.0, 8.0));
    let handled = app.event(press(), at)?;
    assert!(handled.captured, "an arrow at the end keeps the press");
    assert!(!app.focused());
    assert!(app.sent().is_empty());
    Ok(())
}

/// Each arrow's fade is its own (K203): the one the pointer left fades out
/// while the other fades in.
#[test]
fn the_arrows_fade_each_by_itself() -> TestResult {
    let arrow = |r, g, b| {
        InputRule::new().step_arrow(IconPatch::new().color(native_theme::Color::rgb(r, g, b)))
    };
    let patch = ThemePatch::new()
        .widget_rules(WidgetPatchMap::new().input(InputPatch::new()))
        .input(arrow(1.0, 0.0, 0.0))
        .input(arrow(0.0, 0.0, 1.0).states(WidgetState::HOVER));
    let r = native_theme::Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let mut app = App::new(&r, 5, 0..=100, |field| field)?;
    let [up, down] = app.arrows();
    let colour = |app: &App<i32>, index: usize| {
        let state = app
            .window
            .tree
            .children
            .first()
            .and_then(state_of::<State<P>>);
        let arrows = StepArrows::of(&app.r).ok()?;
        state.and_then(|state| {
            let shown = state.shown?.get(index).copied()?;
            arrows
                .paint(state.arrows.get(index)?, shown, false, Color::BLACK)
                .color
        })
    };
    let _ = app.at(0, NONE)?;
    let _ = app.at(100, over(up))?;
    let _ = app.at(300, over(up))?;
    assert_eq!(colour(&app, 0), Some(Color::from_rgb(0.0, 0.0, 1.0)));
    let _ = app.at(400, over(down))?;
    let _ = app.at(450, over(down))?;
    for index in [0, 1] {
        let c = colour(&app, index).ok_or("no colour")?;
        assert!(
            (c.r - 0.5).abs() < 0.06 && (c.b - 0.5).abs() < 0.06,
            "{c:?}"
        );
    }
    Ok(())
}
