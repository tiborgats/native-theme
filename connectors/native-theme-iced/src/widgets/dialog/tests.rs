use iced::advanced::renderer::Headless as _;
use iced_core::Renderer as _;
use iced_core::keyboard::key::Named;
use iced_core::time::{Duration, Instant};
use iced_core::widget::operation::{self, Focusable, TextInput, focusable};
use iced_core::{InputMethod, clipboard, window};
use iced_test::runtime::user_interface::{Cache, State as UiState, UserInterface};
use iced_widget::{column, container, text};
use native_theme::{
    DialogEntranceStyle, MotionPreference, Paint, Preset, Theme as Model, ThemeContext, Timing,
};

use super::*;
use crate::widgets::drop_down::tests::{held_key, key_event, not_static_noto_sans};
use crate::widgets::text_field::tests::{TestResult, assert_between, kde, renderer};
use crate::widgets::{ButtonKind, DropDown, TextArea, TextField};

mod areas;
mod entrance;
mod narrow;
mod own_row;
mod shares;

type View<'a> = Element<'a, Msg, Theme, iced::Renderer>;

/// What builds an application's view.
type Build = fn(&App) -> Mapped<View<'_>>;

#[derive(Clone, Debug, PartialEq)]
enum Msg {
    /// The window's button.
    Opener,
    Ok,
    Cancel,
    Away,
    /// A button in the content.
    Inner,
    Typed(String),
    Submitted,
    Picked(String),
    /// An edit, move or scroll in the text area, which the application
    /// performs.
    Edited(iced_widget::text_editor::Action),
    /// A number the number field sent.
    Number(i32),
    /// The button of a row of roles at this index pressed.
    Role(usize),
    /// The row the table or the list chose.
    Row(usize),
}

/// The application: what its view shows and what it was sent.
struct App {
    r: ResolvedTheme,
    open: bool,
    /// Whether the dialog stays when it is answered.
    stays: bool,
    id: &'static str,
    title: &'static str,
    typed: String,
    content: Content,
    /// The text area's text.
    area: iced_widget::text_editor::Content<iced::Renderer>,
    /// Whether the window still has its button.
    opener: bool,
    size: Size,
    log: Vec<Msg>,
    /// The number field's number.
    number: i32,
    /// Whether the footer is one Close button, in place of OK and Cancel.
    lone_close: bool,
    /// The row the table or the list has chosen.
    row: Option<usize>,
}

#[derive(Clone, Copy, PartialEq)]
enum Content {
    /// Room of a size.
    Box(f32, f32),
    /// A text field and a button.
    Form,
    /// A drop-down.
    List,
    /// A text area.
    Area,
    /// A [`crate::widgets::NumberField`] of 0 to 100.
    Number,
    /// iced_aw's number input of 0 to 100 in [`crate::widgets::number_arrows`].
    #[cfg(feature = "iced_aw")]
    AwNumber,
    /// A [`crate::widgets::Table`] of two columns over two rows.
    Table,
    /// A [`crate::widgets::List`] of three rows.
    Rows,
}

impl App {
    fn new(r: ResolvedTheme, content: Content) -> Self {
        Self {
            r,
            open: true,
            stays: false,
            id: "dialog",
            title: "Title",
            typed: String::new(),
            content,
            area: iced_widget::text_editor::Content::with_text("hello world\nsecond line"),
            opener: true,
            size: Size::new(400.0, 300.0),
            log: Vec::new(),
            number: 5,
            lone_close: false,
            row: None,
        }
    }

    fn take(&mut self, message: Msg) {
        match &message {
            Msg::Opener => self.open = true,
            Msg::Ok | Msg::Cancel | Msg::Away => self.open = self.stays,
            Msg::Typed(text) => self.typed.clone_from(text),
            Msg::Number(number) => self.number = *number,
            Msg::Edited(action) => self.area.perform(action.clone()),
            Msg::Row(row) => self.row = Some(*row),
            Msg::Inner | Msg::Submitted | Msg::Picked(_) | Msg::Role(_) => {}
        }
        self.log.push(message);
    }

    /// The window: a button and a field at its top left corner.
    fn window(&self) -> Mapped<View<'_>> {
        let r = &self.r;
        let other = TextField::new(r, "", "")?
            .width(90.0)
            .on_input(Msg::Typed)
            .id("window-field");
        let mut all = column![];
        if self.opener {
            let opener = Button::new(r, ButtonKind::Plain, text("Open"))?
                .on_press_maybe(Some(Msg::Opener))
                .id("opener");
            all = all.push(opener);
        }
        Ok(container(all.push(other))
            .width(Length::Fill)
            .height(Length::Fill)
            .into())
    }

    fn body(&self) -> Mapped<View<'_>> {
        let r = &self.r;
        Ok(match self.content {
            Content::Box(width, height) => Space::new().width(width).height(height).into(),
            Content::Form => {
                let field = TextField::new(r, "", &self.typed)?
                    .width(120.0)
                    .on_input(Msg::Typed)
                    .id("field");
                let inner = Button::new(r, ButtonKind::Plain, text("Inner"))?
                    .on_press_maybe(Some(Msg::Inner))
                    .id("inner");
                column![field, inner].into()
            }
            Content::List => {
                const OPTIONS: [&str; 3] = ["one", "two", "three"];
                static SHOWN: &str = "one";
                DropDown::new(r, &OPTIONS[..], Some(&SHOWN), |one: &str| {
                    Msg::Picked(one.to_owned())
                })?
                .width(120.0)
                .id("list")
                .into()
            }
            Content::Area => TextArea::new(r, &self.area)?
                .on_action(Msg::Edited)
                .id("area")
                .width(120.0)
                .height(Length::Fixed(60.0))
                .into(),
            Content::Number => {
                crate::widgets::NumberField::new(r, self.number, 0..=100, Msg::Number)?
                    .id("number")
                    .into()
            }
            #[cfg(feature = "iced_aw")]
            Content::AwNumber => {
                let input = iced_aw::widget::NumberInput::new(&self.number, 0..=100, Msg::Number)
                    .id("number");
                crate::widgets::number_arrows(r, input)?
            }
            Content::Table => {
                let columns = ["Name", "Size"]
                    .map(|title| crate::widgets::Column::titled(r, title))
                    .into();
                let rows = (0..2)
                    .map(|_| vec![text("Cell").into(), text("Cell").into()])
                    .collect();
                crate::widgets::Table::new(r, columns, rows, self.row, Msg::Row)?
                    .id("table")
                    .into()
            }
            Content::Rows => {
                let rows = ["one", "two", "three"].map(|label| View::from(text(label)));
                crate::widgets::List::new(r, rows, self.row, Msg::Row)?
                    .id("rows")
                    .into()
            }
        })
    }

    fn view(&self) -> Mapped<View<'_>> {
        let r = &self.r;
        let button = |kind, label, message, id| {
            Mapped::Ok(
                Button::new(r, kind, text(label))?
                    .on_press_maybe(Some(message))
                    .id(id),
            )
        };
        let footer = if self.lone_close {
            vec![button(ButtonKind::Plain, "Close", Msg::Cancel, "close")?]
        } else {
            vec![
                button(ButtonKind::Default, "OK", Msg::Ok, "ok")?,
                button(ButtonKind::Plain, "Cancel", Msg::Cancel, "cancel")?,
            ]
        };
        Ok(Dialog::new(r, self.window()?, self.body()?)?
            .title(self.title)
            .footer(footer)
            .on_dismiss(Msg::Away)
            .open(self.open)
            .id(self.id)
            .into())
    }
}

/// The application run as iced's runtime runs one.
struct Stage {
    app: App,
    view: fn(&App) -> Mapped<View<'_>>,
    cache: Cache,
    renderer: iced::Renderer,
    start: Instant,
    cursor: mouse::Cursor,
    shot: Vec<u8>,
    /// Whether the last frame asked for another.
    redraw: bool,
    interaction: mouse::Interaction,
    /// The text an input method composes in the field with the focus.
    composed: Option<String>,
}

impl Stage {
    fn new(app: App) -> Result<Self, String> {
        Self::of(app, App::view)
    }

    fn of(app: App, view: fn(&App) -> Mapped<View<'_>>) -> Result<Self, String> {
        Ok(Self {
            app,
            view,
            cache: Cache::new(),
            renderer: renderer()?,
            start: Instant::now(),
            cursor: mouse::Cursor::Unavailable,
            shot: Vec::new(),
            redraw: false,
            interaction: mouse::Interaction::None,
            composed: None,
        })
    }

    /// The dialog settled: its frames at 0 and 1000 ms.
    fn settled(app: App) -> Result<Self, Box<dyn std::error::Error>> {
        let mut stage = Self::new(app)?;
        stage.frame(0)?;
        stage.frame(1000)?;
        Ok(stage)
    }

    /// `events` in one go, and each message they send to the application.
    fn send(&mut self, events: &[Event]) -> Mapped<()> {
        self.sent(events).map(|_| ())
    }

    /// Tab, or Shift+Tab where `back`, as the application takes it: to the
    /// widgets first, and where none takes the key, iced's `focus_next` or
    /// `focus_previous` (`keyboard::listen` sees only the keys no widget
    /// took).
    fn tab(&mut self, back: bool) -> Mapped<()> {
        let modifiers = if back {
            keyboard::Modifiers::SHIFT
        } else {
            keyboard::Modifiers::empty()
        };
        let key = held_key(keyboard::Key::Named(Named::Tab), None, false, modifiers);
        let taken = self.sent(&[key])?;
        if taken.contains(&iced_core::event::Status::Captured) {
            return Ok(());
        }
        if back {
            self.operate(focusable::focus_previous::<()>())
        } else {
            self.operate(focusable::focus_next::<()>())
        }
    }

    /// As [`Self::send`], and whether each event was taken.
    fn sent(&mut self, events: &[Event]) -> Mapped<Vec<iced_core::event::Status>> {
        let mut messages = Vec::new();
        let cache = std::mem::take(&mut self.cache);
        let view = (self.view)(&self.app)?;
        let mut ui = UserInterface::build(view, self.app.size, cache, &mut self.renderer);
        let (state, statuses) = ui.update(
            events,
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        self.cache = ui.into_cache();
        if let UiState::Updated {
            mouse_interaction,
            redraw_request,
            input_method,
            ..
        } = state
        {
            self.composed = match input_method {
                InputMethod::Enabled { preedit, .. } => preedit
                    .map(|preedit| preedit.content)
                    .filter(|text| !text.is_empty()),
                InputMethod::Disabled => None,
            };
            self.interaction = mouse_interaction;
            self.redraw = redraw_request == window::RedrawRequest::NextFrame;
        }
        for message in messages {
            self.app.take(message);
        }
        Ok(statuses)
    }

    /// The frame `ms` ms in, drawn over white.
    fn frame(&mut self, ms: u64) -> Mapped<()> {
        let now = self.start + Duration::from_millis(ms);
        self.send(&[Event::Window(window::Event::RedrawRequested(now))])?;
        let redraw = self.redraw;
        let cache = std::mem::take(&mut self.cache);
        let view = (self.view)(&self.app)?;
        let mut ui = UserInterface::build(view, self.app.size, cache, &mut self.renderer);
        let _ = ui.update(
            &[],
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut Vec::new(),
        );
        let style = renderer::Style {
            text_color: Color::BLACK,
        };
        ui.draw(&mut self.renderer, &Theme::Light, &style, self.cursor);
        self.cache = ui.into_cache();
        self.redraw = redraw;
        let physical = Size::new(self.app.size.width as u32, self.app.size.height as u32);
        self.shot = self.renderer.screenshot(physical, 1.0, Color::WHITE);
        Ok(())
    }

    fn px(&self, x: f32, y: f32) -> [u8; 3] {
        let i = (y as usize * self.app.size.width as usize + x as usize) * 4;
        match self.shot.get(i..i + 3) {
            Some(&[r, g, b]) => [r, g, b],
            _ => [u8::MAX; 3],
        }
    }

    fn operate(&mut self, operation: impl Operation + 'static) -> Mapped<()> {
        let cache = std::mem::take(&mut self.cache);
        let view = (self.view)(&self.app)?;
        let mut ui = UserInterface::build(view, self.app.size, cache, &mut self.renderer);
        let mut current: Box<dyn Operation> = Box::new(operation);
        loop {
            ui.operate(&self.renderer, current.as_mut());
            let operation::Outcome::Chain(next) = current.finish() else {
                break;
            };
            current = next;
        }
        self.cache = ui.into_cache();
        Ok(())
    }

    fn focus(&mut self, id: &'static str) -> Mapped<()> {
        self.operate(focusable::focus(widget::Id::new(id)))
    }

    /// What the operations reach: each id's bounds, and the focused ones.
    fn reach(&mut self) -> Mapped<Reach> {
        let cache = std::mem::take(&mut self.cache);
        let view = (self.view)(&self.app)?;
        let mut ui = UserInterface::build(view, self.app.size, cache, &mut self.renderer);
        let mut reach = Reach::default();
        ui.operate(&self.renderer, &mut reach);
        self.cache = ui.into_cache();
        Ok(reach)
    }

    fn focused(&mut self) -> Mapped<Vec<widget::Id>> {
        Ok(self.reach()?.focused)
    }

    fn bounds(&mut self, id: &'static str) -> Result<Rectangle, Box<dyn std::error::Error>> {
        let id = widget::Id::new(id);
        let reach = self.reach()?;
        let found = reach.bounds.iter().find(|(own, _)| *own == id);
        Ok(found.map(|(_, bounds)| *bounds).ok_or("no such widget")?)
    }

    fn move_to(&mut self, at: Point) -> Mapped<()> {
        self.cursor = mouse::Cursor::Available(at);
        self.send(&[Event::Mouse(mouse::Event::CursorMoved { position: at })])
    }

    fn press(&mut self, at: Point) -> Mapped<()> {
        self.move_to(at)?;
        let press = mouse::Event::ButtonPressed(mouse::Button::Left);
        self.send(&[Event::Mouse(press)])
    }

    fn release(&mut self, at: Point) -> Mapped<()> {
        self.move_to(at)?;
        let release = mouse::Event::ButtonReleased(mouse::Button::Left);
        self.send(&[Event::Mouse(release)])
    }

    fn click(&mut self, at: Point) -> Mapped<()> {
        self.press(at)?;
        self.release(at)
    }

    fn key(&mut self, key: Named) -> Mapped<()> {
        self.send(&[named(key)])
    }

    /// The messages since the last call.
    fn log(&mut self) -> Vec<Msg> {
        std::mem::take(&mut self.app.log)
    }
}

/// See [`Stage::reach`].
#[derive(Default)]
struct Reach {
    bounds: Vec<(widget::Id, Rectangle)>,
    focused: Vec<widget::Id>,
    /// The bounds of each control that takes the focus.
    focusables: Vec<Rectangle>,
}

impl Operation for Reach {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn container(&mut self, id: Option<&widget::Id>, bounds: Rectangle) {
        self.bounds.extend(id.cloned().map(|id| (id, bounds)));
    }

    fn focusable(&mut self, id: Option<&widget::Id>, bounds: Rectangle, state: &mut dyn Focusable) {
        self.focusables.push(bounds);
        self.container(id, bounds);
        if state.is_focused() {
            self.focused
                .push(id.cloned().unwrap_or_else(|| widget::Id::new("unnamed")));
        }
    }

    fn text_input(
        &mut self,
        id: Option<&widget::Id>,
        bounds: Rectangle,
        _state: &mut dyn TextInput,
    ) {
        self.container(id, bounds);
    }
}

fn named(key: Named) -> Event {
    key_event(keyboard::Key::Named(key), None, false)
}

fn ids<const N: usize>(ids: [&'static str; N]) -> Vec<widget::Id> {
    ids.map(widget::Id::new).to_vec()
}

fn bytes(color: Color) -> [u8; 3] {
    [color.r, color.g, color.b].map(|c| (c * 255.0).round() as u8)
}

/// `over` at `share` over `under`.
fn mixed(under: [u8; 3], over: [u8; 3], share: f32) -> [u8; 3] {
    let mut out = under;
    for (out, over) in out.iter_mut().zip(over) {
        let under = f32::from(*out);
        *out = (under + (f32::from(over) - under) * share).round() as u8;
    }
    out
}

fn dark() -> ResolvedTheme {
    Model::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark())
}

/// kde-breeze's look under Qt Widgets' `QDialog` rule, as a theme file can
/// state it (kde-breeze states `KirigamiDialog`).
pub(crate) fn qdialog() -> ResolvedTheme {
    let mut r = kde();
    r.dialog.interaction = Some(DialogInteraction::QDialog);
    r
}

fn panel_fill(r: &ResolvedTheme) -> Result<[u8; 3], Box<dyn std::error::Error>> {
    let fill = crate::fill_of(&r.dialog.panel, "dialog.panel")?.ok_or("no fill")?;
    Ok(bytes(fill))
}

/// A point of the window away from its controls and the dialog.
const AWAY: Point = Point::new(390.0, 290.0);

/// Whether the panel's fill is at the middle of its content `y` down, at
/// `share` of its opacity over the scrim.
#[track_caller]
fn assert_panel(stage: &Stage, (x, y): (f32, f32), fill: [u8; 3], share: f32, what: &str) {
    let under = mixed([255; 3], [0; 3], 0.3 * share);
    assert_between(stage.px(x, y), under, fill, share, what);
}

/// The panel's bounds where it stands.
fn panel(stage: &mut Stage) -> Result<Rectangle, Box<dyn std::error::Error>> {
    stage.bounds("dialog")
}

/// For a test of kde-breeze's close button, which [`close_icon_button`]
/// builds only where the icon theme has its icon: where this process is not
/// already the fixture's child, the result of running the test `name` (its
/// path from the crate root) again in a child process
/// ([`crate::icon_fixture`]) whose icon themes `breeze` and `breeze-dark`
/// hold `window-close-symbolic` and `window-close`, so the button stands
/// whether or not the system has Breeze (CI's runner has none); `None`
/// where the test runs here, in that child or where there is no such
/// fixture (not Linux, or without `system-icons`).
fn in_close_icons_child(name: &str) -> Option<TestResult> {
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    {
        use crate::icon_fixture::{self, Child};
        const CLOSE: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M3 3h10v10H3z"/></svg>"#;
        if !icon_fixture::in_child() {
            let ran = icon_fixture::run(name, Child::kde("breeze"), |icons| {
                for theme in ["breeze", "breeze-dark"] {
                    icon_fixture::write_scalable_theme(
                        icons,
                        theme,
                        &[("window-close-symbolic", CLOSE), ("window-close", CLOSE)],
                    )?;
                }
                Ok(())
            });
            return Some(ran.map_err(Into::into));
        }
    }
    let _ = name;
    None
}

/// Whether this process is the child [`in_close_icons_child`] starts.
fn in_the_fixtures_child() -> bool {
    #[cfg(all(target_os = "linux", feature = "system-icons"))]
    {
        crate::icon_fixture::in_child()
    }
    #[cfg(not(all(target_os = "linux", feature = "system-icons")))]
    {
        false
    }
}

/// kde-breeze's dialog comes up from 36 px below over 200 ms by
/// `QuadInOut`, fading in, and the scrim with it: at 50, 100 and 200 ms an
/// eighth, half and all of the opacity, 31.5, 18 and 0 px low.
#[test]
fn dialog_rises_and_fades_by_its_entrance() -> TestResult {
    let r = dark();
    assert_eq!(r.dialog.entrance_distance, Some(36.0));
    let fill = panel_fill(&r)?;
    let mut stage = Stage::new(App::new(r, Content::Box(200.0, 80.0)))?;
    let at = panel(&mut stage)?;
    let x = at.x + at.width / 2.0;
    for (ms, share, low) in [
        (0, 0.0, 36.0),
        (50, 0.125, 31.5),
        (100, 0.5, 18.0),
        (200, 1.0, 0.0),
    ] {
        stage.frame(ms)?;
        assert_eq!(stage.redraw, ms < 200, "{ms} ms");
        let what = format!("{ms} ms");
        assert_between(stage.px(390.0, 2.0), [255; 3], [0; 3], 0.3 * share, &what);
        // Inside the panel at its lower end, which is below the settled
        // one's, and above its upper end, where the panel is not yet.
        let foot = at.y + at.height + low;
        assert_panel(&stage, (x, foot - 4.0), fill, share, &what);
        if share > 0.0 && low > 4.0 {
            let inside = stage.px(x, at.y + low + 4.0);
            let above = stage.px(x, at.y + low - 3.0);
            let apart = i16::from(above[0]) - i16::from(inside[0]);
            assert!(
                f32::from(apart) > 100.0 * share,
                "{what}: {above:?} above, {inside:?} in"
            );
        }
    }
    Ok(())
}

/// With an entrance and an exit of 0 ms, under less motion, without a
/// stated entrance, and where no curve draws a transition, the dialog is
/// whole in its first frame, in its place, and gone in the one that closes
/// it.
#[test]
fn durations_of_zero_show_it_at_once() -> TestResult {
    let none = {
        let context = ThemeContext::dark().with_motion(MotionPreference::None);
        Model::preset(Preset::KdeBreeze).resolve(&context)
    };
    let mut zero = dark();
    let mut broken = dark();
    for (r, duration, timing) in [
        (&mut zero, Some(0), None),
        (
            &mut broken,
            None,
            Some(Timing::CubicBezier(2.0, 0.0, 0.5, 1.0)),
        ),
    ] {
        let d = &mut r.dialog;
        for transition in [&mut d.entrance_transition, &mut d.exit_transition] {
            let transition = transition.as_mut().ok_or("no transition")?;
            if let Some(duration) = duration {
                transition.duration_ms = duration;
            }
            if let Some(timing) = timing {
                transition.timing = timing;
            }
        }
    }
    let mut still = dark();
    still.dialog.entrance = None;
    for r in [none, zero, broken, still] {
        let fill = panel_fill(&r)?;
        let mut stage = Stage::new(App::new(r, Content::Box(200.0, 80.0)))?;
        let at = panel(&mut stage)?;
        stage.frame(0)?;
        assert!(!stage.redraw);
        assert_panel(
            &stage,
            (at.x + 20.0, at.y + at.height - 4.0),
            fill,
            1.0,
            "open",
        );
        assert_between(stage.px(390.0, 2.0), [255; 3], [0; 3], 0.3, "the scrim");
        stage.app.open = false;
        stage.frame(10)?;
        assert_eq!(stage.px(390.0, 2.0), [255; 3], "the scrim is gone");
        assert_eq!(stage.px(at.x + 20.0, at.y + at.height - 4.0), [255; 3]);
    }
    Ok(())
}

/// `ScaleFade` is drawn as `Fade` where the theme states no scale to start
/// from: the panel stands in its place in every frame.
#[test]
fn a_scale_fade_is_drawn_as_a_fade() -> TestResult {
    for entrance in [DialogEntranceStyle::ScaleFade, DialogEntranceStyle::Fade] {
        let mut r = dark();
        r.dialog.entrance = Some(entrance);
        let fill = panel_fill(&r)?;
        let mut stage = Stage::new(App::new(r, Content::Box(200.0, 80.0)))?;
        let at = panel(&mut stage)?;
        for (ms, share) in [(0, 0.0), (50, 0.125), (100, 0.5), (200, 1.0)] {
            stage.frame(ms)?;
            let what = format!("{entrance:?}, {ms} ms");
            for y in [at.y + 4.0, at.y + at.height - 4.0] {
                assert_panel(&stage, (at.x + 120.0, y), fill, share, &what);
            }
        }
    }
    Ok(())
}

/// In a window of 200 × 120, content of 400 × 300: the panel is the window
/// less kde-breeze's 8 on each side, and the window where the theme states
/// no margin.
#[test]
fn dialog_stays_inside_a_small_window() -> TestResult {
    for margin in [Some(8.0), None] {
        let mut r = kde();
        assert_eq!(r.dialog.window_margin, Some(8.0));
        r.dialog.window_margin = margin;
        let mut app = App::new(r, Content::Box(400.0, 300.0));
        app.size = Size::new(200.0, 120.0);
        let mut stage = Stage::new(app)?;
        let edge = margin.unwrap_or_default();
        let want = Rectangle {
            x: edge,
            y: edge,
            width: 200.0 - edge - edge,
            height: 120.0 - edge - edge,
        };
        assert_eq!(panel(&mut stage)?, want);
    }
    Ok(())
}

/// The panel is as wide as the widest of its three parts with their
/// paddings, and as wide as it may be where the theme says so; never below
/// its least size or above its greatest.
#[test]
fn the_widest_part_sets_the_width() -> TestResult {
    let mut stage = Stage::new(App::new(kde(), Content::Box(300.0, 20.0)))?;
    // 8 of padding and the line on each side.
    assert_eq!(panel(&mut stage)?.width, 318.0);
    stage.app.content = Content::Box(10.0, 20.0);
    let by_footer = panel(&mut stage)?;
    let (ok, cancel) = (stage.bounds("ok")?, stage.bounds("cancel")?);
    let row = cancel.x + cancel.width - ok.x;
    // The footer's 8 a side from the panel's outer edge (K255).
    assert_eq!(by_footer.width, (row + 16.0).ceil());
    stage.app.title = "A title that is wider than the two buttons are";
    assert!(panel(&mut stage)?.width > by_footer.width);

    let mut wide = kde();
    wide.dialog.width_from_content = Some(false);
    let mut stage = Stage::new(App::new(wide, Content::Box(10.0, 20.0)))?;
    assert_eq!(panel(&mut stage)?.width, 384.0);

    let mut bounded = kde();
    bounded.dialog.panel.min_size = [Some(250.0), Some(200.0)];
    bounded.dialog.panel.max_size = [Some(260.0), Some(210.0)];
    let mut stage = Stage::new(App::new(bounded, Content::Box(10.0, 20.0)))?;
    assert_eq!(panel(&mut stage)?.size(), Size::new(250.0, 200.0));
    let cancel = stage.bounds("cancel")?;
    let at = panel(&mut stage)?;
    assert_about(at.y + at.height - cancel.y - cancel.height, 8.0);
    stage.app.content = Content::Box(380.0, 280.0);
    assert_eq!(panel(&mut stage)?.size(), Size::new(260.0, 210.0));
    Ok(())
}

/// kde-breeze's header 8, 8, 9, 8 (from the panel's outer edge, K255) and
/// footer 8 stand apart from the content's 8, 8, 0, 8; where the theme states
/// only one of the two, the panel's, 8 here, goes round everything.
#[test]
fn dialog_three_paddings() -> TestResult {
    if let Some(ran) = in_close_icons_child("widgets::dialog::tests::dialog_three_paddings") {
        return ran;
    }
    let mut r = kde();
    let line = crate::stated_line(&r.dialog.title).ok_or("no line")?;
    let close = {
        let mut stage = Stage::new(App::new(r.clone(), Content::Form))?;
        let (at, field) = (panel(&mut stage)?, stage.bounds("field")?);
        let (inner, ok) = (stage.bounds("inner")?, stage.bounds("ok")?);
        let head = field.y - at.y - 8.0;
        assert_eq!(field.x - at.x, 9.0);
        assert_about(ok.y - inner.y - inner.height, 8.0);
        assert_about(at.y + at.height - ok.y - ok.height, 8.0);
        head - 8.0 - 9.0
    };
    assert!(close >= line, "the header holds the title's line: {close}");

    r.dialog.footer_padding = None;
    r.dialog.panel.padding.bottom = 8.0;
    r.layout.widget_gap = Some(5.0);
    let mut stage = Stage::new(App::new(r, Content::Form))?;
    let (at, field) = (panel(&mut stage)?, stage.bounds("field")?);
    let (inner, ok) = (stage.bounds("inner")?, stage.bounds("ok")?);
    assert_about(field.y - at.y, 9.0 + close + 5.0);
    assert_about(ok.y - inner.y - inner.height, 5.0);
    assert_about(at.y + at.height - ok.y - ok.height, 9.0);
    Ok(())
}

/// `got` is `want`, or up to a pixel more: the parts end on whole pixels.
#[track_caller]
fn assert_about(got: f32, want: f32) {
    assert!((-0.01..1.0).contains(&(got - want)), "{got}, not {want}");
}

/// The lines under the header and above the footer, across the panel inside
/// its own line, are there while the content scrolls and not else.
#[test]
fn area_line_only_while_the_content_scrolls() -> TestResult {
    let r = kde();
    let Some(native_theme::Stroke::Uniform { color, .. }) = r.dialog.area_line else {
        return Err("no area line".into());
    };
    let (line, fill) = (bytes(to_color(color)), panel_fill(&r)?);
    for (height, scrolls) in [(60.0, false), (600.0, true)] {
        let mut stage = Stage::settled(App::new(r.clone(), Content::Box(200.0, height)))?;
        let (at, ok) = (panel(&mut stage)?, stage.bounds("ok")?);
        let x = at.x + 60.0;
        // The header ends 9 below the title, the footer begins 8 above the
        // buttons.
        let foot = ok.y - 8.0;
        let want = if scrolls { line } else { fill };
        assert_eq!(stage.px(x, foot), want, "above the footer at {height}");
        assert_eq!(stage.px(x, foot + 1.0), fill);
        assert_eq!(stage.px(at.x + 1.0, foot), want, "to the panel's own line");
        let lines = (at.y as usize + 4..foot as usize)
            .filter(|&y| stage.px(x, y as f32) == line)
            .count();
        assert_eq!(lines, usize::from(scrolls), "under the header at {height}");
    }
    Ok(())
}

/// Where `dialog.area_line_placement` is `FooterOverMore` (gnome-rows.md
/// GN-92.11) the line stands on the last row above the footer while more of
/// the content lies below, at its top and in its middle, and is gone at its
/// end; there is none under the header.
#[test]
fn the_line_above_the_footer_goes_at_the_contents_end() -> TestResult {
    let mut r = kde();
    r.dialog.area_line_placement = Some(DialogAreaLinePlacement::FooterOverMore);
    let Some(native_theme::Stroke::Uniform { color, .. }) = r.dialog.area_line else {
        return Err("no area line".into());
    };
    let line = bytes(to_color(color));
    let mut stage = Stage::settled(App::new(r, Content::Box(200.0, 600.0)))?;
    let (at, ok) = (panel(&mut stage)?, stage.bounds("ok")?);
    // The footer begins 8 above the buttons.
    let (x, foot) = (at.x + 60.0, ok.y - 8.0);
    stage.move_to(at.center())?;
    for (ms, by, more) in [
        (1100, 0.0, true),
        (1200, -60.0, true),
        (1300, -5000.0, false),
    ] {
        let wheel = mouse::Event::WheelScrolled {
            delta: mouse::ScrollDelta::Pixels { x: 0.0, y: by },
        };
        stage.send(&[Event::Mouse(wheel)])?;
        stage.frame(ms)?;
        let rows: Vec<usize> = (at.y as usize + 4..ok.y as usize)
            .filter(|&y| stage.px(x, y as f32) == line)
            .collect();
        let want = if more {
            vec![foot as usize - 1]
        } else {
            Vec::new()
        };
        assert_eq!(rows, want, "after {by}");
    }
    Ok(())
}

/// Under windows-11 the line stands above the command area alone, in a
/// dialog whose content scrolls and in one whose content does not
/// (windows-rows.md W-16, W-39), in a row of its own 24 above the buttons;
/// drawn while the content scrolls alone, the second had none.
#[test]
fn windows_line_stands_over_the_command_area_always() -> TestResult {
    let r = Model::preset(Preset::Windows11).resolve(&ThemeContext::light());
    let pad = r.dialog.footer_padding.as_ref().ok_or("no padding")?.top;
    let row = crate::fill_of(&r.dialog.button_row, "dialog.button_row")?.ok_or("no row")?;
    let fills = [panel_fill(&r)?, bytes(row)];
    for height in [60.0, 600.0] {
        let mut stage = Stage::settled(App::new(r.clone(), Content::Box(200.0, height)))?;
        let (at, ok) = (panel(&mut stage)?, stage.bounds("ok")?);
        // Beside the title and the content's scroll bar.
        let x = at.x + at.width - 60.0;
        let want = ok.y - pad - 1.0;
        let rows: Vec<f32> = (at.y as usize + 4..ok.y as usize)
            .map(|y| y as f32)
            .filter(|&y| !fills.contains(&stage.px(x, y)))
            .collect();
        assert!(!rows.is_empty(), "no line at {height}");
        // A line between two pixels is on both.
        let near = rows.iter().all(|y| (y - want).abs() < 1.0);
        assert!(near, "at {height}: {rows:?}, not {want}");
    }
    Ok(())
}

/// The fill the theme states for the button row (WinUI's command space) is
/// laid over the panel's, inside its line, from where the footer begins to
/// the panel's foot; above it, and where none is stated, the panel's shows.
#[test]
fn the_button_rows_fill_reaches_the_panels_foot() -> TestResult {
    let red = native_theme::Color::rgb(1.0, 0.0, 0.0);
    for stated in [false, true] {
        let mut r = kde();
        assert!(!r.dialog.button_row.stated.contains(PartStated::FILL));
        if stated {
            r.dialog.button_row.fill = Paint::solid(red);
            r.dialog.button_row.stated |= PartStated::FILL;
        }
        let panel_fill = panel_fill(&r)?;
        let row = if stated { [255, 0, 0] } else { panel_fill };
        let mut stage = Stage::settled(App::new(r, Content::Box(200.0, 60.0)))?;
        let (at, ok) = (panel(&mut stage)?, stage.bounds("ok")?);
        // The footer begins 8 above the buttons; the panel's line is 1.
        let (x, top, foot) = (at.center_x(), ok.y - 8.0, at.y + at.height);
        assert_eq!(stage.px(x, top - 1.0), panel_fill, "{stated}: above it");
        assert_eq!(stage.px(x, top), row, "{stated}: its first row");
        assert_eq!(stage.px(x, foot - 2.0), row, "{stated}: its last row");
        assert_ne!(stage.px(x, foot - 1.0), [255, 0, 0], "{stated}: the line");
        assert_eq!(stage.px(at.x + 1.0, top), row, "{stated}: its first column");
        assert_ne!(stage.px(at.x, top), [255, 0, 0], "{stated}: the line");
        // A round corner's pixel inside the line stays clear of the fill.
        assert_ne!(stage.px(at.x, foot - 1.0), [255, 0, 0], "{stated}");
    }
    Ok(())
}

/// At 1.5 a panel from 100.5 to 400.5 is drawn on the pixels 151 to 601,
/// its line of 1 two of them: the button row and the area lines run from
/// 153 to 599. Inset by the line as stated they began on 152, over it.
#[test]
fn what_lies_within_the_panels_line_starts_past_its_pixels() {
    let panel = Rectangle {
        x: 100.5,
        y: 50.0,
        width: 300.0,
        height: 200.0,
    };
    let edges = |within: Rectangle, scale: f32| {
        [
            within.x,
            within.y,
            within.x + within.width,
            within.y + within.height,
        ]
        .map(|edge| edge * scale)
    };
    let within = crate::scale::with_scale(Some(1.5), || within_line(panel, 1.0));
    for (edge, want) in edges(within, 1.5)
        .into_iter()
        .zip([153.0, 77.0, 599.0, 373.0])
    {
        assert!((edge - want).abs() < 1e-3, "{within:?}: {edge}, not {want}");
    }
    let unstated = edges(within_line(panel, 1.0), 1.0);
    assert_eq!(unstated, [101.5, 51.0, 399.5, 249.0]);
}

/// Between two device pixels, at 1.25 and 1.5, the line above the footer is
/// drawn as the same line by iced's own quad, as a menu's separator is: on
/// wgpu on whole device pixels.
#[test]
fn the_area_lines_are_as_sharp_as_a_separator() -> TestResult {
    let r = kde();
    let Some(native_theme::Stroke::Uniform { color, .. }) = r.dialog.area_line else {
        return Err("no area line".into());
    };
    let (line, fill) = (
        to_color(color),
        crate::fill_of(&r.dialog.panel, "dialog.panel")?.ok_or("no fill")?,
    );
    for height in [300.0, 301.0, 302.0, 303.0] {
        let mut app = App::new(r.clone(), Content::Box(200.0, 600.0));
        app.size.height = height;
        let mut stage = Stage::settled(app)?;
        let (at, ok) = (panel(&mut stage)?, stage.bounds("ok")?);
        let bounds = Rectangle {
            x: at.x + 1.0,
            y: ok.y - 8.0,
            width: at.width - 2.0,
            height: 1.0,
        };
        let mut own = renderer()?;
        let window = Rectangle::with_size(stage.app.size);
        own.reset(window);
        for (bounds, color) in [(window, fill), (bounds, line)] {
            let quad = Quad {
                bounds,
                ..Quad::default()
            };
            own.fill_quad(quad, color);
        }
        for scale in [1.25_f32, 1.5] {
            let size = Size::new(
                (400.0 * scale).round() as u32,
                (height * scale).round() as u32,
            );
            let column = |renderer: &mut iced::Renderer| -> Vec<[u8; 3]> {
                let shot = renderer.screenshot(size, scale, Color::WHITE);
                let x = (at.center_x() * scale) as usize;
                let y = (bounds.y * scale) as usize;
                (y - 3..y + 4)
                    .filter_map(|y| {
                        let i = (y * size.width as usize + x) * 4;
                        shot.get(i..i + 3)?.try_into().ok()
                    })
                    .collect()
            };
            let (drawn, want) = (column(&mut stage.renderer), column(&mut own));
            assert_eq!(drawn.len(), 7);
            assert_eq!(drawn, want, "{} at {scale}", bounds.y);
        }
    }
    Ok(())
}

/// While the dialog is open the window behind takes no press and no focus,
/// and shows no pointer; Tab goes through the dialog and from its last
/// control to the first, Shift+Tab the other way round: under `QDialog`
/// the content, the buttons and the close button, under kde-breeze's
/// `KirigamiDialog` the buttons, the close button and the content (K234),
/// where a press and release outside also dismisses it (K189).
/// An operation that takes the focus away takes it from the last control too.
#[test]
fn dialog_keeps_pointer_and_tab_inside() -> TestResult {
    if let Some(ran) =
        in_close_icons_child("widgets::dialog::tests::dialog_keeps_pointer_and_tab_inside")
    {
        return ran;
    }
    let kirigami = ["ok", "cancel", "unnamed", "field", "inner"];
    let widgets = ["field", "inner", "ok", "cancel", "unnamed"];
    for (r, order, away) in [(kde(), kirigami, true), (qdialog(), widgets, false)] {
        let mut stage = Stage::settled(App::new(r, Content::Form))?;
        stage.app.stays = true;
        let opener = Point::new(10.0, 10.0);
        stage.press(opener)?;
        assert_eq!(stage.interaction, mouse::Interaction::Idle);
        assert_eq!(stage.log(), []);
        stage.release(opener)?;
        let want_away = if away { vec![Msg::Away] } else { Vec::new() };
        assert_eq!(stage.log(), want_away, "{order:?}");

        stage.focus("opener")?;
        assert_eq!(stage.focused()?, []);
        let mut round = Vec::new();
        for _ in 0..5 {
            stage.operate(focusable::focus_next::<()>())?;
            round.extend(stage.focused()?);
        }
        let mut want = ids(order);
        assert_eq!(round, want, "{order:?}");
        let [first, .., last] = order;
        stage.operate(focusable::focus_next::<()>())?;
        assert_eq!(stage.focused()?, ids([first]));
        let mut back = Vec::new();
        for _ in 0..5 {
            stage.operate(focusable::focus_previous::<()>())?;
            back.extend(stage.focused()?);
        }
        want.reverse();
        assert_eq!(back, want, "{order:?}");

        // From the first control, and from the last.
        stage.operate(focusable::unfocus::<()>())?;
        assert_eq!(stage.focused()?, []);
        stage.operate(focusable::focus_previous::<()>())?;
        assert_eq!(stage.focused()?, ids([last]));
        stage.operate(focusable::unfocus::<()>())?;
        assert_eq!(stage.focused()?, []);
        stage.operate(focusable::focus_next::<()>())?;
        assert_eq!(stage.focused()?, ids([first]));
    }
    Ok(())
}

/// Tab in a dialog of one control leaves the focus on it, a field's caret at
/// its end, as iced's focus puts it.
#[test]
fn tab_stays_on_the_only_control() -> TestResult {
    fn lone(app: &App) -> Mapped<View<'_>> {
        let field = TextField::new(&app.r, "", "text")?
            .on_input(|_| Msg::Away)
            .id("alone");
        Ok(Dialog::new(&app.r, iced_widget::Space::new(), field)?.into())
    }
    let mut stage = Stage::of(App::new(kde(), Content::Form), lone)?;
    stage.focus("alone")?;
    stage.operate(focusable::focus_next::<()>())?;
    assert_eq!(stage.focused()?, ids(["alone"]));
    stage.operate(focusable::focus_previous::<()>())?;
    assert_eq!(stage.focused()?, ids(["alone"]));
    Ok(())
}

/// The crate's Tab operations in a dialog whose content is one field
/// "abc", under kde-breeze's `input.interaction` `QLineEdit`: their
/// wrap-round stays in the dialog and a field it reaches selects all its
/// text (K957, K1157). Under `QDialog` Shift+Tab from the field, the
/// first control, goes round to the close button and Tab from there back
/// to the field; under `KirigamiDialog` Tab from the field, the last, goes
/// round to OK and Shift+Tab from OK back to the field; with no rule stated
/// they go round as under `QDialog`.
#[test]
fn the_tab_operations_go_round_in_a_dialog_and_select_all() -> TestResult {
    if let Some(ran) = in_close_icons_child(
        "widgets::dialog::tests::the_tab_operations_go_round_in_a_dialog_and_select_all",
    ) {
        return ran;
    }
    fn field_and_footer(app: &App) -> Mapped<View<'_>> {
        let r = &app.r;
        let field = TextField::new(r, "", &app.typed)?
            .width(120.0)
            .on_input(Msg::Typed)
            .id("field");
        let footer = vec![
            Button::new(r, ButtonKind::Default, text("OK"))?
                .on_press_maybe(Some(Msg::Ok))
                .id("ok"),
            Button::new(r, ButtonKind::Plain, text("Cancel"))?
                .on_press_maybe(Some(Msg::Cancel))
                .id("cancel"),
        ];
        Ok(Dialog::new(r, iced_widget::Space::new(), field)?
            .title("Title")
            .footer(footer)
            .on_dismiss(Msg::Away)
            .into())
    }
    let mut none = qdialog();
    none.dialog.interaction = None;
    type Move = fn() -> Box<dyn Operation>;
    let next: Move = || Box::new(crate::widgets::focus_next_by_tab());
    let previous: Move = || Box::new(crate::widgets::focus_previous_by_tab());
    for (r, end, into, out, what) in [
        (qdialog(), "unnamed", next, previous, "QDialog"),
        (kde(), "ok", previous, next, "KirigamiDialog"),
        (none, "unnamed", next, previous, "none stated"),
    ] {
        let mut app = App::new(r, Content::Form);
        app.stays = true;
        "abc".clone_into(&mut app.typed);
        let mut stage = Stage::of(app, field_and_footer)?;
        stage.frame(0)?;
        stage.frame(1000)?;
        stage.focus("field")?;
        stage.operate(out())?;
        assert_eq!(stage.focused()?, ids([end]), "{what}: round out");
        stage.operate(into())?;
        assert_eq!(stage.focused()?, ids(["field"]), "{what}: round in");
        stage.send(&[typed("X")])?;
        assert_eq!(
            stage.log(),
            [Msg::Typed("X".to_owned())],
            "{what}: all selected"
        );
    }
    Ok(())
}

/// `KirigamiDialog`'s doc (K1099, K1102 to K1105), kde-breeze, which states
/// it and `list.interaction` `QtItemView`: a table standing last in the
/// content is the stop Shift+Tab from the dialog itself reaches first;
/// once it holds the focus Tab and Shift+Tab are its own, moving its
/// current cell, past its last cell and back past its first too, and the
/// focus never leaves it; Return and the keypad's Enter in it neither
/// accept nor close the dialog.
#[test]
fn a_table_in_a_kirigami_dialog_keeps_tab_and_enter() -> TestResult {
    if let Some(ran) = in_close_icons_child(
        "widgets::dialog::tests::a_table_in_a_kirigami_dialog_keeps_tab_and_enter",
    ) {
        return ran;
    }
    let r = kde();
    assert_eq!(
        r.dialog.interaction,
        Some(DialogInteraction::KirigamiDialog)
    );
    assert_eq!(
        r.list.interaction,
        Some(native_theme::ListInteraction::QtItemView)
    );
    let mut stage = Stage::settled(App::new(r, Content::Table))?;
    assert_eq!(stage.focused()?, [], "on the dialog itself");
    stage.tab(true)?;
    assert_eq!(
        stage.focused()?,
        ids(["table"]),
        "Shift+Tab from the dialog"
    );
    for back in [false, true] {
        for i in 0..6 {
            stage.tab(back)?;
            assert_eq!(stage.focused()?, ids(["table"]), "{back} {i}");
        }
    }
    let rows: Vec<Msg> = stage.log();
    assert!(
        rows.len() >= 6 && rows.iter().all(|m| matches!(m, Msg::Row(_))),
        "the table's own steps: {rows:?}"
    );
    for (keypad, modifiers) in [
        (false, keyboard::Modifiers::empty()),
        (true, keyboard::Modifiers::empty()),
    ] {
        stage.send(&[enter(keypad, modifiers)])?;
        stage.frame(2000)?;
        let log = stage.log();
        assert!(
            !log.iter()
                .any(|m| matches!(m, Msg::Ok | Msg::Cancel | Msg::Away)),
            "{keypad}: {log:?}"
        );
        assert!(stage.app.open, "{keypad}");
        assert_eq!(stage.focused()?, ids(["table"]), "{keypad}");
    }
    Ok(())
}

/// `KirigamiDialog`'s doc (K1100, K1104): a list, which lets Tab out under
/// `QtItemView`, standing last in the content: Tab from it goes round to
/// the footer's first button, Shift+Tab to the close button before it, and
/// back in it the current row is the one it kept (Down then chooses the
/// row after it).
#[test]
fn a_list_in_a_kirigami_dialog_lets_tab_out_and_keeps_its_row() -> TestResult {
    if let Some(ran) = in_close_icons_child(
        "widgets::dialog::tests::a_list_in_a_kirigami_dialog_lets_tab_out_and_keeps_its_row",
    ) {
        return ran;
    }
    let mut stage = Stage::settled(App::new(kde(), Content::Rows))?;
    stage.tab(true)?;
    assert_eq!(stage.focused()?, ids(["rows"]), "Shift+Tab from the dialog");
    stage.key(Named::ArrowDown)?;
    stage.frame(2000)?;
    assert_eq!(stage.app.row, Some(1), "Down from the first row");
    stage.tab(false)?;
    assert_eq!(stage.focused()?, ids(["ok"]), "Tab round to the footer");
    stage.tab(true)?;
    assert_eq!(stage.focused()?, ids(["rows"]), "Shift+Tab back");
    stage.tab(true)?;
    assert_eq!(stage.focused()?, ids(["unnamed"]), "the close button");
    stage.tab(false)?;
    assert_eq!(stage.focused()?, ids(["rows"]), "Tab back");
    stage.frame(3000)?;
    stage.key(Named::ArrowDown)?;
    stage.frame(4000)?;
    assert_eq!(stage.app.row, Some(2), "the row kept");
    Ok(())
}

/// K255: Kirigami's header counts its padding from the panel's outer edge,
/// the panel's line inside it: kde-breeze's close button, a tool button
/// 34 x 34 with its margin, stands 8 below the panel's outer top and 8 in
/// from its outer right edge, and the header is 8 + 34 + 9 = 51 high, the
/// content's own 8 under it; with no close button, the title's line 25 high,
/// the header is 42. The footer, from the same outer edge, is its buttons'
/// height and 8 above and below them, its buttons' boxes 8 above the outer
/// bottom, 8 in from the outer trailing edge and 6 apart, each frame 1
/// inside its box (K261: at 10 pt Kirigami's boxes are 34 high and the
/// footer 50; these are the theme's buttons round iced's own text); left to
/// right and right to left.
#[test]
fn the_header_is_kirigamis_with_and_without_its_close_button() -> TestResult {
    if let Some(ran) = in_close_icons_child(
        "widgets::dialog::tests::the_header_is_kirigamis_with_and_without_its_close_button",
    ) {
        return ran;
    }
    for rtl in [false, true] {
        let mut r = kde();
        if rtl {
            r.context.direction = Direction::Rtl;
        }
        let mut stage = Stage::settled(App::new(r.clone(), Content::Form))?;
        let (at, field) = (panel(&mut stage)?, stage.bounds("field")?);
        // The header's control, the topmost.
        let close = *(stage.reach()?.focusables.iter())
            .min_by(|a, b| a.y.total_cmp(&b.y))
            .ok_or("no close button")?;
        assert_eq!((close.width, close.height), (34.0, 34.0), "rtl {rtl}");
        assert_eq!(close.y - at.y, 8.0, "rtl {rtl}");
        let side = if rtl {
            close.x - at.x
        } else {
            at.x + at.width - close.x - close.width
        };
        assert_eq!(side, 8.0, "rtl {rtl}");
        assert_eq!(field.y - at.y, 51.0 + 8.0, "rtl {rtl}");
        let (inner, ok) = (stage.bounds("inner")?, stage.bounds("ok")?);
        let cancel = stage.bounds("cancel")?;
        let side = if rtl {
            cancel.x.min(ok.x) - at.x
        } else {
            at.x + at.width - (cancel.x + cancel.width).max(ok.x + ok.width)
        };
        assert_about(side, 8.0);
        assert_about(at.y + at.height - ok.y - ok.height, 8.0);
        assert_about(
            at.y + at.height - inner.y - inner.height,
            8.0 + ok.height + 8.0,
        );
        assert_eq!(r.dialog.button_gap, 6.0);
        let (first, second) = if rtl { (cancel, ok) } else { (ok, cancel) };
        assert_about(second.x - first.x - first.width, 6.0);
        // Cancel's frame, which no focus rings, 1 inside its box.
        let mid = cancel.center_y();
        let beside = stage.px(cancel.x - 1.0, mid);
        assert_eq!(stage.px(cancel.x, mid), beside, "the margin, rtl {rtl}");
        assert_ne!(
            stage.px(cancel.x + 1.0, mid),
            beside,
            "the frame, rtl {rtl}"
        );

        r.dialog.close_button = Some(false);
        assert_eq!(crate::stated_line(&r.dialog.title), Some(25.0));
        let mut stage = Stage::settled(App::new(r, Content::Form))?;
        let (at, field) = (panel(&mut stage)?, stage.bounds("field")?);
        assert_eq!(field.y - at.y, 42.0 + 8.0, "rtl {rtl}");
    }
    Ok(())
}

/// The panel's bounds and the title's of kde-breeze's dialog of a content
/// `content` high and wide, titled "Title", with OK and Cancel and its
/// close button, open in a window of `window`, under a
/// [`crate::widgets::window_scale`] of `scale`.
fn placed(
    content: f32,
    window: Size,
    scale: f32,
) -> Result<(Rectangle, Rectangle), Box<dyn std::error::Error>> {
    let (_, panel, title) = placed_in(content, window, scale)?;
    Ok((panel, title))
}

/// [`placed`] with the window it is open in.
fn placed_in(
    content: f32,
    window: Size,
    scale: f32,
) -> Result<
    (
        crate::widgets::text_field::tests::Window<'static>,
        Rectangle,
        Rectangle,
    ),
    Box<dyn std::error::Error>,
> {
    placed_inset(content, window, scale, None)
}

/// [`placed_in`], the dialog `inset` in from the window's sides where given.
fn placed_inset(
    content: f32,
    window: Size,
    scale: f32,
    inset: Option<f32>,
) -> Result<
    (
        crate::widgets::text_field::tests::Window<'static>,
        Rectangle,
        Rectangle,
    ),
    Box<dyn std::error::Error>,
> {
    placed_under(&kde(), content, window, scale, inset)
}

/// [`placed_inset`] under the theme `r`.
fn placed_under(
    r: &ResolvedTheme,
    content: f32,
    window: Size,
    scale: f32,
    inset: Option<f32>,
) -> Result<
    (
        crate::widgets::text_field::tests::Window<'static>,
        Rectangle,
        Rectangle,
    ),
    Box<dyn std::error::Error>,
> {
    use crate::widgets::text_field::tests::Window;
    let button = |kind, label| -> Mapped<Button<'static, (), iced::Renderer>> {
        Ok(Button::new(r, kind, text(label))?.on_press_maybe(Some(())))
    };
    let base = Space::new().width(Length::Fill).height(Length::Fill);
    let body = Space::new().width(content).height(content);
    let dialog = Dialog::new(r, base, body)?
        .title("Title")
        .footer([
            button(ButtonKind::Default, "OK")?,
            button(ButtonKind::Plain, "Cancel")?,
        ])
        .on_dismiss(())
        .open(true);
    let element: Element<'static, (), Theme, iced::Renderer> = match inset {
        Some(inset) => container(dialog).padding(inset).into(),
        None => dialog.into(),
    };
    let ruled = crate::widgets::window_scale_ruled(Some(scale), r.layout.raster_rule, element);
    let window = Window::new(ruled, window)?;
    let root = Layout::new(&window.node);
    let dialog = match inset {
        Some(_) => root.children().next().ok_or("no dialog")?,
        None => root,
    };
    let panel = dialog.children().nth(1).ok_or("no panel")?;
    let (panel, title) = (panel.bounds(), panel.children().nth(1).ok_or("no title")?);
    let title = title.bounds();
    Ok((window, panel, title))
}

/// Probe G3 (K443): at 0.8 KDE places the title's ink continuously, its
/// first row (threshold 60) ceil(s Y + a) and its last floor(s Y + b), a in
/// (3.8, 4] and b in [15.4, 15.6) (3.9 and 15.5 taken), 11 or 12 rows;
/// iced's renderer draws each glyph's origin on a whole device row, so the
/// title's ink is 11 rows wherever it stands and lies within a row of
/// KDE's: the first row KDE's or one lower, the last KDE's or one higher
/// (the trial for the class U row, the title's box top taken for KDE's Y);
/// skipped where the face is not static Noto Sans Regular.
#[test]
fn at_four_fifths_the_titles_ink_lies_within_a_row_of_kdes() -> TestResult {
    // KDE's rows are the ink of its title in Noto Sans.
    if let Some(reason) = not_static_noto_sans()? {
        // The fixture's child has a home and data dirs of its own, so a
        // face the parent found there may be gone: a skip in the child would
        // pass as its one test passed, its line unseen.
        if in_the_fixtures_child() {
            return Err(format!("in the icon fixture's child: {reason}").into());
        }
        println!("skipped: {reason}");
        return Ok(());
    }
    if let Some(ran) = in_close_icons_child(
        "widgets::dialog::tests::at_four_fifths_the_titles_ink_lies_within_a_row_of_kdes",
    ) {
        return ran;
    }
    let scale = 0.8_f32;
    let mut off = 0;
    for height in 300..310 {
        let size = Size::new(400.0, height as f32);
        let (mut window, panel, title) = placed_in(101.0, size, scale)?;
        let now = Instant::now();
        let _ = window.redraw_at(now);
        let _ = window.redraw_at(now + Duration::from_secs(2));
        let shot = window.shot(scale);
        let (x0, x1) = ((title.x * scale) as u32, ((title.x + 60.0) * scale) as u32);
        let first = ((panel.y + 2.0) * scale) as u32;
        let end = ((title.y + title.height + 4.0) * scale) as u32;
        let rows: Vec<u32> = (first..end)
            .filter(|y| {
                (x0..x1).any(|x| {
                    (window.pixel(&shot, scale, x, *y))
                        .is_some_and(|p| p.iter().any(|c| 255 - *c >= 60))
                })
            })
            .collect();
        let sy = crate::scale::device_scale(scale) * f64::from(title.y);
        let (top, last) = ((sy + 3.9).ceil() as u32, (sy + 15.5).floor() as u32);
        let (Some(&ink_top), Some(&ink_last)) = (rows.first(), rows.last()) else {
            return Err(format!("{height}: no ink").into());
        };
        let what = format!("{height}: ink {ink_top}..{ink_last}, KDE {top}..{last}");
        assert_eq!(ink_last - ink_top, 10, "{what}");
        assert!((top..=top + 1).contains(&ink_top), "{what}");
        assert!((last - 1..=last).contains(&ink_last), "{what}");
        off += usize::from(ink_top != top || ink_last != last);
    }
    assert_eq!(off, 5, "places off by a row of 10");
    Ok(())
}

/// Kirigami's dialog stands at `Math.round((window − panel) / 2)` each way,
/// a whole pixel, the half rounded up, and its title, 25 high beside the
/// close button's 34 at 10 pt, 13 below the panel's top, the odd pixel of
/// the 9 left above it (K269): in windows one pixel apart each way, so that
/// the room left is odd in one of them, at scales 1 and 2.
#[test]
fn the_panel_and_its_title_stand_as_kirigamis() -> TestResult {
    if let Some(ran) =
        in_close_icons_child("widgets::dialog::tests::the_panel_and_its_title_stand_as_kirigamis")
    {
        return ran;
    }
    let mut odd = [false; 2];
    for scale in [1.0, 2.0] {
        for (width, height) in [(400.0, 300.0), (401.0, 301.0)] {
            let window = Size::new(width, height);
            let (panel, title) = placed(101.0, window, scale)?;
            let what = format!("{width} x {height} at {scale}: {panel:?}");
            let ways = [
                (panel.x, width, panel.width),
                (panel.y, height, panel.height),
            ];
            for ((at, room, size), odd) in ways.into_iter().zip(odd.iter_mut()) {
                let spare = room - size;
                *odd |= spare % 2.0 == 1.0;
                assert_eq!(at, ((spare + 1.0) / 2.0).floor(), "{what}");
            }
            assert_eq!(title.height, 25.0, "{what}");
            assert_eq!(title.y - panel.y, 13.0, "{what}: the title {title:?}");
        }
    }
    assert_eq!(odd, [true; 2], "an odd room each way");
    Ok(())
}

/// Core round 44: Kirigami's placement holds only where the theme states it
/// (`layout.overlay_dialog_placement`): under adwaita, which states none,
/// the panel stands at the exact half of the window's room at every scale,
/// the room taken as it is below scale 1 (799 stays 799 at 0.6, where
/// kde-breeze's overlay is 798), not rounded up to a whole pixel.
#[test]
fn a_theme_stating_no_overlay_placement_centres_the_panel_as_iced() -> TestResult {
    let r = Model::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    assert_eq!(
        r.layout.overlay_dialog_placement, None,
        "adwaita states none"
    );
    let mut odd = 0;
    for (scale, window) in [
        (0.6_f32, (799.0_f32, 599.0_f32)),
        (0.6, (801.0, 601.0)),
        (1.0, (801.0, 601.0)),
        (1.0, (800.0, 600.0)),
    ] {
        let room = Size::new(window.0, window.1);
        let (_, panel, _) = placed_under(&r, 101.0, room, scale, None)?;
        let what = format!("{room:?} at {scale}: {panel:?}");
        for (at, room, size) in [
            (panel.x, room.width, panel.width),
            (panel.y, room.height, panel.height),
        ] {
            assert_eq!(at, ((room - size) / 2.0).max(0.0), "{what}");
            if at.fract() != 0.0 {
                odd += 1;
            }
        }
    }
    assert!(
        odd > 0,
        "no case with an odd spare room, where the two rules differ"
    );
    Ok(())
}

/// Below scale 1 Kirigami's dialog stands in the window's overlay, which is
/// the window's logical size as KDE lays a window (rule WIN): r(r(s × v) /
/// s), r(v) = floor(v + 0.5), 801 is 802 at 0.6 and 0.5, 799 is 798 at 0.6
/// and 800 at 0.5; the panel at `Math.round((overlay − panel) / 2)` in it,
/// and drawn at s × that place, its fill from the device column ceil(s (x +
/// 1)) and the device row ceil(s (y + 1)) (kde-more.md K412, K269 (3);
/// `out_p21f_k269_place.txt`, 48 of 48: at 0.75 x 304 and 305 fill from 229
/// and 230, at 0.5 x 305 from 153), the pixel before it the 1 px border
/// (#ced1d4 at 1) over the part of it the border covers and the fill over
/// the rest, as Qt Quick draws a rectangle's border (K269 (3) at 0.75:
/// #dadddf, #e7e8ea and #f3f4f4 where it covers three quarters, half and a
/// quarter of it, over the fill #ffffff).
#[test]
fn below_one_the_panel_stands_in_the_overlay_as_kirigamis() -> TestResult {
    for (scale, window, overlay) in [
        (0.6_f32, (801.0_f32, 601.0_f32), (802.0_f32, 602.0_f32)),
        (0.6, (799.0, 599.0), (798.0, 598.0)),
        (0.5, (801.0, 601.0), (802.0, 602.0)),
        (0.5, (799.0, 599.0), (800.0, 600.0)),
        (0.75, (800.0, 600.0), (800.0, 600.0)),
        (0.75, (801.0, 601.0), (801.0, 601.0)),
        (0.75, (799.0, 599.0), (799.0, 599.0)),
    ] {
        let (mut window, panel, _) = placed_in(101.0, Size::new(window.0, window.1), scale)?;
        let what = format!("{overlay:?} at {scale}: {panel:?}");
        for (at, room, size) in [
            (panel.x, overlay.0, panel.width),
            (panel.y, overlay.1, panel.height),
        ] {
            assert_eq!(at, ((room - size) / 2.0 + 0.5).floor(), "{what}");
        }
        let now = Instant::now();
        let _ = window.redraw_at(now);
        let _ = window.redraw_at(now + Duration::from_secs(2));
        let shot = window.shot(scale);
        let s = crate::scale::device_scale(scale);
        let device = |v: f32| (s * f64::from(v)).floor() as u32;
        let (middle_x, middle_y) = (
            device(panel.x + panel.width / 2.0),
            device(panel.y + panel.height / 2.0),
        );
        let fill = window
            .pixel(&shot, scale, middle_x, middle_y)
            .ok_or("no pixel")?;
        for (v, along_x) in [(panel.x, true), (panel.y, false)] {
            let end = s * f64::from(v + 1.0);
            let first = (end - 1e-9).ceil();
            // The pixel before the fill's first: the border over its part
            // `share` of it, the fill over the rest, where the panel holds
            // it whole.
            let (before, share) = (first - 1.0, end - (first - 1.0));
            let at = |i: f64| {
                let i = i as u32;
                if along_x {
                    window.pixel(&shot, scale, i, middle_y)
                } else {
                    window.pixel(&shot, scale, middle_x, i)
                }
            };
            let off = |p: Option<[u8; 3]>, want: [f64; 3]| {
                p.map_or(f64::MAX, |p| {
                    (p.iter().zip(want))
                        .map(|(got, want)| (f64::from(*got) - want).abs())
                        .fold(0.0, f64::max)
                })
            };
            let whole = fill.map(f64::from);
            let way = if along_x { "column" } else { "row" };
            assert!(
                off(at(first), whole) <= 1.0,
                "{what}: the fill on {way} {first}: {:?}",
                at(first)
            );
            if share < 1.0 - 1e-9 && s * f64::from(v) <= before + 1e-9 {
                let line = [0xce_u8, 0xd1, 0xd4].map(f64::from);
                let mut mixed = whole;
                for (mixed, line) in mixed.iter_mut().zip(line) {
                    *mixed = line * share + *mixed * (1.0 - share);
                }
                // tiny-skia covers the pixel in quarters (the class E row
                // on tiny-skia's quarters): a share off them an eighth of
                // the step from the line to the fill off at most.
                let quarters = (share * 4.0 - (share * 4.0).round()).abs() < 1e-6;
                let step = (whole[0] - line[0]).abs();
                let held = if quarters { 2.0 } else { step / 8.0 + 1.0 };
                assert!(
                    off(at(before), mixed) <= held,
                    "{what}: {way} {before} at the border's share {share}: {:?} for {mixed:?}",
                    at(before)
                );
            }
        }
    }
    Ok(())
}

/// Below scale 1 only the window's room is laid as KDE lays a window: a
/// dialog 20 in from the sides of a window 841 × 641 (839 × 639) has the
/// room 801 × 601 (799 × 599), which at 0.6 would be 802 × 602 (798 × 598)
/// as a window, and stands in its middle as given, 20 in from the window's,
/// for a content 101 and 102 high and wide, so that the room left is even
/// in some.
#[test]
fn below_one_a_smaller_room_is_taken_as_it_is() -> TestResult {
    let (scale, inset) = (0.6_f32, 20.0_f32);
    let mut even = false;
    for window in [Size::new(841.0, 641.0), Size::new(839.0, 639.0)] {
        for content in [101.0, 102.0] {
            let (_, panel, _) = placed_inset(content, window, scale, Some(inset))?;
            let what = format!("{window:?}, {content}: {panel:?}");
            for (at, room, size) in [
                (panel.x, window.width - 2.0 * inset, panel.width),
                (panel.y, window.height - 2.0 * inset, panel.height),
            ] {
                even |= (room - size) % 2.0 == 0.0;
                assert_eq!(at, inset + ((room - size) / 2.0 + 0.5).floor(), "{what}");
            }
        }
    }
    assert!(even, "an even room left");
    Ok(())
}

/// kde-more.md K334 (4): beside the close button, 34 high at y 8 at every
/// size, Kirigami's title of height h lies at y = 8 + ceil((34 - h) / 2),
/// the odd pixel above it: 7 pt h 18 at y 16, 8 pt 21 at 15, 9 pt 22 at
/// 14, 11 pt 28 at 11, 12 pt 29 at 11, 13.5 pt 33 at 9, 14 pt 35 at 8,
/// the header then as high as the title, the close button with its odd
/// pixel below at 8. The layout places the title `middle_down` of the
/// header's room left below its top, the odd pixel above, and the close
/// button with it below.
#[test]
fn the_title_beside_the_close_button_lies_as_kirigamis_at_every_size() {
    const CLOSE: f32 = 34.0;
    for (h, y) in [
        (18.0, 16.0),
        (21.0, 15.0),
        (22.0, 14.0),
        (28.0, 11.0),
        (29.0, 11.0),
        (33.0, 9.0),
        (35.0, 8.0_f32),
    ] {
        let head = f32::max(h, CLOSE);
        assert_eq!(8.0 + middle_down(head - h, true), y, "h {h}");
        assert_eq!(8.0 + middle_down(head - CLOSE, false), 8.0, "h {h}: close");
        assert_eq!(
            8.0 + title_down(head - h, true, true),
            y,
            "h {h}: title_down"
        );
    }
}

/// kde-more.md K754 (review 45, M1): beside the close button, 34 high at y
/// 8, a title of the fractional heights 24.2, 24.6, 25.01, 25.4, 25.5,
/// 25.9, 26.5, 27.3 and 30.7 lies at y 13, 13, 12, 12, 12, 12, 12, 11 and
/// 10 where the theme states `RoundedHalfUp`: 8 + r((34 − h) / 2), not
/// 8 + ceil((34 − h) / 2), which gives 13 at 25.01 to 25.9 and 12 at 27.3;
/// the close button stays at 8. Where the theme states no placement it is
/// at the exact half.
#[test]
fn a_title_of_a_fractional_height_lies_as_k754_read() {
    const CLOSE: f32 = 34.0;
    for (h, y) in [
        (24.2_f32, 13.0),
        (24.6, 13.0),
        (25.01, 12.0),
        (25.4, 12.0),
        (25.5, 12.0),
        (25.9, 12.0),
        (26.5, 12.0),
        (27.3, 11.0),
        (30.7, 10.0),
    ] {
        assert_eq!(8.0 + title_down(CLOSE - h, true, true), y, "h {h}");
        assert_eq!(8.0 + title_down(0.0, false, true), 8.0, "h {h}: close");
        assert_eq!(
            title_down(CLOSE - h, true, false),
            (CLOSE - h) / 2.0,
            "h {h}"
        );
    }
}

/// K270: a spin box with the focus in a dialog leaves Escape to it, after a
/// typed change and after an Up: the first press closes the dialog, and the
/// number changed stays, 42 typed or 6 stepped from 5, with nothing more sent
/// as it closes; with Escape's own text (winit's `"\u{1b}"`) and without
/// it; the crate's number field and iced_aw's in `number_arrows`.
#[test]
fn escape_in_a_number_field_closes_the_dialog_and_keeps_the_number() -> TestResult {
    let contents = [
        (Content::Number, "NumberField"),
        #[cfg(feature = "iced_aw")]
        (Content::AwNumber, "iced_aw's"),
    ];
    let escapes = [None, Some("\u{1b}")];
    for (content, name) in contents {
        for text in escapes {
            for typing in [true, false] {
                let mut stage = Stage::settled(App::new(kde(), content))?;
                stage.focus("number")?;
                let what = format!("{name}, typing {typing}, Escape's text {text:?}");
                if typing {
                    stage.operate(operation::text_input::select_all(widget::Id::new("number")))?;
                    stage.send(&[typed("4")])?;
                    stage.send(&[typed("2")])?;
                } else {
                    stage.key(Named::ArrowUp)?;
                }
                let number = if typing { 42 } else { 6 };
                assert_eq!(stage.app.number, number, "{what}");
                let _ = stage.log();
                let escape = key_event(keyboard::Key::Named(Named::Escape), text, false);
                stage.send(&[escape])?;
                assert_eq!(stage.log(), [Msg::Away], "{what}");
                assert!(!stage.app.open, "{what}: closed at the first press");
                stage.frame(2000)?;
                assert_eq!(stage.log(), [], "{what}: nothing more as it closes");
                assert_eq!(stage.app.number, number, "{what}");
            }
        }
    }
    Ok(())
}

/// The close button under the pointer changes itself alone: nothing of the
/// header or the panel moves.
#[test]
fn close_button_hover_keeps_the_header() -> TestResult {
    if let Some(ran) =
        in_close_icons_child("widgets::dialog::tests::close_button_hover_keeps_the_header")
    {
        return ran;
    }
    let mut stage = Stage::settled(App::new(kde(), Content::Box(200.0, 40.0)))?;
    let (at, reach) = (panel(&mut stage)?, stage.reach()?);
    let button = *reach.focusables.last().ok_or("no close button")?;
    assert_eq!(at.x + at.width - button.x - button.width, 8.0);
    assert!(button.width < 40.0, "a tool button: {button:?}");
    let rest = stage.shot.clone();
    let on = button.center();
    stage.move_to(on)?;
    for ms in [1100, 2000] {
        stage.frame(ms)?;
    }
    assert_eq!(panel(&mut stage)?, at);
    assert_ne!(stage.shot, rest, "the button shows the pointer");
    let width = stage.app.size.width as usize;
    let changed: Vec<_> = (rest.as_chunks::<4>().0.iter())
        .zip(stage.shot.as_chunks::<4>().0)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, _)| Point::new((i % width) as f32, (i / width) as f32))
        .collect();
    let button = button.expand(1.0);
    assert!(
        changed.iter().all(|point| button.contains(*point)),
        "{at:?}: {changed:?}"
    );
    stage.click(on)?;
    assert_eq!(stage.log(), [Msg::Away]);
    Ok(())
}

/// Closed, kde-breeze's dialog sinks and fades as it came, over 200 ms: at
/// 100 ms 18 px low at half its opacity, the scrim at 0.15. Until it is gone
/// the window behind takes no press and the dialog neither.
#[test]
fn the_dialog_leaves_backwards_and_keeps_the_window_until_gone() -> TestResult {
    let r = dark();
    let fill = panel_fill(&r)?;
    let mut stage = Stage::settled(App::new(r, Content::Box(200.0, 80.0)))?;
    let (at, ok) = (panel(&mut stage)?, stage.bounds("ok")?);
    stage.app.open = false;
    stage.frame(2000)?;
    stage.frame(2100)?;
    assert!(stage.redraw);
    assert_between(stage.px(390.0, 2.0), [255; 3], [0; 3], 0.15, "the scrim");
    let foot = at.y + at.height + 18.0;
    assert_panel(&stage, (at.x + 20.0, foot - 4.0), fill, 0.5, "the panel");

    let opener = Point::new(10.0, 10.0);
    stage.click(opener)?;
    stage.click(Point::new(ok.center_x(), ok.center_y() + 18.0))?;
    for key in [Named::Enter, Named::Escape] {
        stage.key(key)?;
    }
    assert_eq!(stage.log(), []);
    stage.cursor = mouse::Cursor::Unavailable;
    stage.frame(2200)?;
    assert_eq!(stage.px(390.0, 2.0), [255; 3]);
    assert_eq!(stage.px(at.x + 20.0, at.y + at.height - 4.0), [255; 3]);
    stage.click(opener)?;
    assert_eq!(stage.log(), [Msg::Opener]);
    Ok(())
}

/// Escape, and a press and release outside the panel, send the message, one
/// message for a view; neither does without one.
#[test]
fn escape_and_a_release_outside_dismiss() -> TestResult {
    let mut app = App::new(kde(), Content::Box(200.0, 40.0));
    app.stays = true;
    let mut stage = Stage::settled(app)?;
    stage.send(&[named(Named::Escape), named(Named::Escape)])?;
    assert_eq!(stage.log(), [Msg::Away]);
    stage.press(AWAY)?;
    assert_eq!(stage.log(), [], "not at the press");
    stage.release(AWAY)?;
    assert_eq!(stage.log(), [Msg::Away]);

    fn firm(app: &App) -> Mapped<View<'_>> {
        Ok(Dialog::new(&app.r, app.window()?, app.body()?)?
            .id("dialog")
            .into())
    }
    let mut stage = Stage::of(App::new(kde(), Content::Box(200.0, 40.0)), firm)?;
    stage.frame(0)?;
    stage.frame(1000)?;
    stage.key(Named::Escape)?;
    stage.click(AWAY)?;
    assert_eq!(stage.log(), []);
    assert_eq!(stage.reach()?.focusables, [], "no close button");
    Ok(())
}

/// Where the theme states no `dialog.interaction` (adwaita), the dialog,
/// which iced lacks, binds no platform key (`native_theme`'s
/// `DialogWidget::interaction`): it opens with no control focused; Enter,
/// Ctrl+Return, Escape and a press and release outside the panel send
/// nothing; Tab goes as iced's `focus_next` goes, past the last control to
/// none, and the base stays out of its reach; and at close the focus goes
/// back to no control.
#[test]
fn without_an_interaction_the_dialog_binds_no_key() -> TestResult {
    let mut adwaita = native_theme::Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    assert_eq!(adwaita.dialog.interaction, None);
    adwaita.button.interaction = None;
    let mut app = App::new(adwaita.clone(), Content::Form);
    app.stays = true;
    let mut stage = Stage::settled(app)?;
    assert_eq!(stage.focused()?, [], "no first focus");
    stage.send(&[named(Named::Enter)])?;
    stage.send(&[enter(false, keyboard::Modifiers::CTRL)])?;
    stage.send(&[named(Named::Escape)])?;
    stage.frame(1010)?;
    stage.click(AWAY)?;
    stage.frame(1020)?;
    assert_eq!(stage.log(), [], "no key and no press outside");
    // adwaita states no close button, and with no `button.interaction` its
    // buttons are no Tab stops, as iced's: the field is the only control.
    assert_ne!(stage.app.r.dialog.close_button, Some(true));
    stage.focus("cancel")?;
    assert_eq!(stage.focused()?, [], "a button takes no focus");
    stage.focus("field")?;
    stage.operate(focusable::focus_next::<()>())?;
    assert_eq!(stage.focused()?, [], "past the last control");
    stage.operate(focusable::focus_next::<()>())?;
    assert_eq!(stage.focused()?, ids(["field"]), "the first again");

    let mut app = App::new(adwaita, Content::Form);
    app.open = false;
    let mut stage = Stage::settled(app)?;
    stage.focus("window-field")?;
    stage.app.open = true;
    stage.frame(2000)?;
    stage.frame(3000)?;
    assert_eq!(stage.focused()?, [], "the window's field unfocused");
    stage.app.open = false;
    stage.frame(4000)?;
    stage.frame(4300)?;
    assert_eq!(stage.focused()?, [], "no focus given back");
    Ok(())
}

/// Under kde-breeze's `KirigamiDialog` (K234, K377) the dialog opens with
/// the focus on none of its controls, the window's field's taken; Enter
/// presses no button, with no control focused and with the focus on the
/// default button or another one; Escape dismisses it; at close the
/// window's field gets the focus back; opened again, the dialog gives the
/// focus that was on Cancel to OK (K939). Return, the keypad's Enter and
/// Ctrl, Shift or Alt with either press neither OK, Cancel, the title's
/// close button nor a button of the content (K940, K1012).
#[test]
fn under_kirigamis_rule_enter_presses_no_button() -> TestResult {
    let r = kde();
    assert_eq!(
        r.dialog.interaction,
        Some(DialogInteraction::KirigamiDialog)
    );
    let mut app = App::new(r, Content::Form);
    app.open = false;
    app.stays = true;
    let mut stage = Stage::settled(app)?;
    stage.focus("window-field")?;
    stage.app.open = true;
    stage.frame(2000)?;
    stage.frame(3000)?;
    assert_eq!(stage.focused()?, [], "on the dialog itself");
    stage.key(Named::Enter)?;
    stage.frame(3010)?;
    assert_eq!(stage.log(), [], "no control focused");
    let none = keyboard::Modifiers::empty();
    let modified = [
        keyboard::Modifiers::CTRL,
        keyboard::Modifiers::SHIFT,
        keyboard::Modifiers::ALT,
    ];
    // OK, Cancel, the title's close button and a button of the content:
    // Return, the keypad's Enter and Ctrl, Shift or Alt with either (K940,
    // K1012).
    let keys: Vec<(bool, keyboard::Modifiers)> = [false, true]
        .into_iter()
        .flat_map(|keypad| {
            std::iter::once(none)
                .chain(modified)
                .map(move |m| (keypad, m))
        })
        .collect();
    for id in ["ok", "cancel", "unnamed", "inner"] {
        for &(keypad, modifiers) in &keys {
            focus_on(&mut stage, id)?;
            stage.send(&[enter(keypad, modifiers)])?;
            stage.frame(3020)?;
            assert_eq!(stage.log(), [], "{id} focused, {keypad} {modifiers:?}");
            assert!(stage.app.open, "{id}, {keypad} {modifiers:?}");
        }
    }
    stage.focus("cancel")?;
    stage.key(Named::Escape)?;
    assert_eq!(stage.log(), [Msg::Away]);
    stage.app.open = false;
    stage.frame(4000)?;
    stage.frame(4300)?;
    assert_eq!(stage.focused()?, ids(["window-field"]), "given back");
    stage.app.open = true;
    stage.frame(5000)?;
    stage.frame(6000)?;
    assert_eq!(stage.focused()?, ids(["ok"]), "opened again");
    Ok(())
}

/// Closes the open dialog of `stage` by Escape at `ms`, opens it again
/// and gives the control with the focus then.
fn reopened(stage: &mut Stage, ms: u64) -> Result<Vec<widget::Id>, Box<dyn std::error::Error>> {
    stage.key(Named::Escape)?;
    assert_eq!(stage.log(), [Msg::Away], "Escape at {ms}");
    stage.app.open = false;
    stage.frame(ms)?;
    stage.frame(ms + 1000)?;
    stage.app.open = true;
    stage.frame(ms + 2000)?;
    stage.frame(ms + 3000)?;
    Ok(stage.focused()?)
}

/// A Kirigami dialog opened again gives the focus back to the control that
/// had it as it closed (K939): a field of the content, a button of it and
/// the title's close button to themselves; a footer button, Cancel too,
/// to the accepting one, OK; none to none; in a dialog whose footer is
/// one Close button, a footer button to the footer itself, which Tab
/// leaves for that button. Opened the first time, and as a dialog of
/// another id, on none. The same under less motion, where the dialog goes
/// in the frame that closes it.
#[test]
fn a_kirigami_dialog_opened_again_gives_the_focus_back() -> TestResult {
    if let Some(ran) = in_close_icons_child(
        "widgets::dialog::tests::a_kirigami_dialog_opened_again_gives_the_focus_back",
    ) {
        return ran;
    }
    reopens_where_the_focus_was(kde())?;
    let still = {
        let context = ThemeContext::light().with_motion(MotionPreference::None);
        Model::preset(Preset::KdeBreeze).resolve(&context)
    };
    assert!(
        crate::widgets::appear::Comings::dialog(&still)
            .exit
            .is_none(),
        "precondition: no exit motion"
    );
    reopens_where_the_focus_was(still)
}

fn reopens_where_the_focus_was(r: ResolvedTheme) -> TestResult {
    let mut app = App::new(r.clone(), Content::Form);
    app.stays = true;
    let mut stage = Stage::settled(app)?;
    assert_eq!(stage.focused()?, [], "the first time");
    let mut ms = 2000;
    for (id, want) in [
        ("field", "field"),
        ("inner", "inner"),
        ("unnamed", "unnamed"),
        ("cancel", "ok"),
        ("ok", "ok"),
    ] {
        focus_on(&mut stage, id)?;
        assert_eq!(reopened(&mut stage, ms)?, ids([want]), "{id} at the close");
        ms += 4000;
    }
    stage.operate(focusable::unfocus::<()>())?;
    assert_eq!(reopened(&mut stage, ms)?, [], "none at the close");
    ms += 4000;

    focus_on(&mut stage, "inner")?;
    stage.key(Named::Escape)?;
    stage.app.open = false;
    stage.frame(ms)?;
    stage.frame(ms + 1000)?;
    stage.app.id = "another";
    stage.app.open = true;
    stage.frame(ms + 2000)?;
    stage.frame(ms + 3000)?;
    assert_eq!(stage.focused()?, [], "another dialog");
    ms += 4000;

    let mut app = App::new(r, Content::Form);
    app.stays = true;
    app.lone_close = true;
    let mut stage = Stage::settled(app)?;
    stage.focus("close")?;
    assert_eq!(
        reopened(&mut stage, ms)?,
        ids(["unnamed"]),
        "the footer itself"
    );
    let footer = stage
        .reach()?
        .focusables
        .first()
        .copied()
        .ok_or("no stop")?;
    let close = stage.bounds("close")?;
    assert!(
        footer.contains(close.center()),
        "the first stop, the footer round the Close button: {footer:?}"
    );
    stage.send(&[enter(false, keyboard::Modifiers::empty())])?;
    stage.key(Named::Space)?;
    stage.frame(ms + 3100)?;
    assert_eq!(stage.log(), [], "the footer takes no key");
    stage.operate(focusable::focus_next::<()>())?;
    assert_eq!(stage.focused()?, ids(["close"]), "Tab: its button");
    Ok(())
}

fn space_up() -> Event {
    let key = keyboard::Key::Named(Named::Space);
    Event::Keyboard(keyboard::Event::KeyReleased {
        key: key.clone(),
        modified_key: key,
        physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Space),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::empty(),
    })
}

/// Gives the focus to the control of `id`, the close button, which has
/// none, by Tab from Cancel, the control before it under Kirigami's rule.
fn focus_on(stage: &mut Stage, id: &'static str) -> Mapped<()> {
    if id == "unnamed" {
        stage.focus("cancel")?;
        stage.operate(focusable::focus_next::<()>())
    } else {
        stage.focus(id)
    }
}

fn rtl(mut r: ResolvedTheme) -> ResolvedTheme {
    r.context.direction = Direction::Rtl;
    r
}

/// Under both rules Space presses a focused button at its release (K956,
/// K957): OK accepts, Cancel rejects, and under Kirigami's the title's
/// close button rejects too.
#[test]
fn space_presses_a_dialogs_button_at_its_release() -> TestResult {
    if let Some(ran) = in_close_icons_child(
        "widgets::dialog::tests::space_presses_a_dialogs_button_at_its_release",
    ) {
        return ran;
    }
    let cases = [
        (kde(), "ok", Msg::Ok),
        (kde(), "cancel", Msg::Cancel),
        (kde(), "unnamed", Msg::Away),
        (qdialog(), "ok", Msg::Ok),
        (qdialog(), "cancel", Msg::Cancel),
    ];
    for (r, id, message) in cases {
        let mut stage = Stage::settled(App::new(r, Content::Form))?;
        focus_on(&mut stage, id)?;
        stage.key(Named::Space)?;
        assert_eq!(stage.log(), [], "{id}: nothing at the press");
        stage.send(&[space_up()])?;
        assert_eq!(stage.log(), [message], "{id}: at the release");
    }
    Ok(())
}

/// Under `QDialog` (K959) the arrows on a push button walk the Tab order and
/// go round, Left and Right swapped from right to left, Up and Down not; a
/// field keeps its arrows.
#[test]
fn qdialogs_arrows_walk_the_tab_order() -> TestResult {
    if let Some(ran) =
        in_close_icons_child("widgets::dialog::tests::qdialogs_arrows_walk_the_tab_order")
    {
        return ran;
    }
    use Named::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
    for (r, next, back) in [
        (qdialog(), ArrowRight, ArrowLeft),
        (rtl(qdialog()), ArrowLeft, ArrowRight),
    ] {
        let mut stage = Stage::settled(App::new(r, Content::Form))?;
        stage.focus("inner")?;
        for (key, to) in [
            (next, "ok"),
            (ArrowDown, "cancel"),
            (next, "unnamed"),
            (next, "field"),
        ] {
            stage.key(key)?;
            assert_eq!(stage.focused()?, ids([to]), "{key:?} to {to}");
        }
        stage.key(next)?;
        assert_eq!(stage.focused()?, ids(["field"]), "the field's own");
        stage.focus("ok")?;
        for (key, to) in [(back, "inner"), (ArrowUp, "field")] {
            stage.key(key)?;
            assert_eq!(stage.focused()?, ids([to]), "{key:?} to {to}");
        }
        stage.focus("field")?;
        stage.operate(focusable::focus_previous::<()>())?;
        assert_eq!(stage.focused()?, ids(["unnamed"]), "the last");
        stage.key(next)?;
        assert_eq!(stage.focused()?, ids(["field"]), "round");
        assert_eq!(stage.log(), [], "no arrow presses a button");
    }
    Ok(())
}

/// Under Kirigami's rule (K958) Left and Right among the footer's buttons go
/// by their side on the screen, stopping at the row's end, the row mirrored
/// from right to left; Up and Down do nothing there, and no arrow does on
/// the close button or a button of the content; under no rule stated no
/// arrow moves the focus.
#[test]
fn kirigamis_arrows_go_by_the_footers_sides() -> TestResult {
    if let Some(ran) =
        in_close_icons_child("widgets::dialog::tests::kirigamis_arrows_go_by_the_footers_sides")
    {
        return ran;
    }
    use Named::{ArrowDown, ArrowLeft, ArrowRight, ArrowUp};
    for (r, toward_cancel, toward_ok) in [
        (kde(), ArrowRight, ArrowLeft),
        (rtl(kde()), ArrowLeft, ArrowRight),
    ] {
        let mut stage = Stage::settled(App::new(r, Content::Form))?;
        stage.focus("ok")?;
        for (key, to) in [
            (toward_ok, "ok"),
            (toward_cancel, "cancel"),
            (toward_cancel, "cancel"),
            (ArrowUp, "cancel"),
            (ArrowDown, "cancel"),
            (toward_ok, "ok"),
        ] {
            stage.key(key)?;
            assert_eq!(stage.focused()?, ids([to]), "{key:?} to {to}");
        }
        for id in ["unnamed", "inner"] {
            focus_on(&mut stage, id)?;
            assert_eq!(stage.focused()?, ids([id]), "{id}");
            for key in [ArrowLeft, ArrowRight, ArrowUp, ArrowDown] {
                stage.key(key)?;
                assert_eq!(stage.focused()?, ids([id]), "{key:?} on {id}");
            }
        }
        assert_eq!(stage.log(), [], "no arrow presses a button");
    }
    let mut r = kde();
    r.dialog.interaction = None;
    let mut stage = Stage::settled(App::new(r, Content::Form))?;
    stage.focus("ok")?;
    for key in [ArrowLeft, ArrowRight, ArrowUp, ArrowDown] {
        stage.key(key)?;
        assert_eq!(stage.focused()?, ids(["ok"]), "{key:?} under none");
    }
    Ok(())
}

/// Under `QDialog`, with the tools area's line stated
/// (`window.tools_area_placement` `QtMainWindow`), the panel's row 0 is
/// that line, #b9bbbd light (K950), and its row 1 is not; under
/// kde-breeze's Kirigami dialog, and under `QDialog` with no placement,
/// row 0 is the panel's own.
#[test]
fn a_qdialog_draws_the_tools_areas_line_on_its_row_0() -> TestResult {
    let mut unplaced = qdialog();
    unplaced.window.tools_area_placement = None;
    for (what, r, drawn) in [
        ("QDialog", qdialog(), true),
        ("Kirigami", kde(), false),
        ("no placement", unplaced, false),
    ] {
        let line = [0xb9, 0xbb, 0xbd];
        let mut stage = Stage::settled(App::new(r, Content::Box(200.0, 80.0)))?;
        let at = panel(&mut stage)?;
        let x = at.x + at.width / 2.0;
        assert_eq!(stage.px(x, at.y) == line, drawn, "{what}: row 0");
        assert_ne!(stage.px(x, at.y + 1.0), line, "{what}: row 1");
    }
    // A rounded panel: the line between its top corners' arcs alone.
    let r = qdialog();
    let [left, right, ..] = dialog_look(&r)?.panel.radii();
    assert!(left > 1.0 && right > 1.0, "precondition: rounded");
    let line = [0xb9, 0xbb, 0xbd];
    let mut stage = Stage::settled(App::new(r, Content::Box(200.0, 80.0)))?;
    let at = panel(&mut stage)?;
    assert_ne!(stage.px(at.x, at.y), line, "the top left corner");
    assert_ne!(
        stage.px(at.x + at.width - 1.0, at.y),
        line,
        "the top right corner"
    );
    assert_eq!(stage.px(at.x + left, at.y), line, "past the left arc");
    assert_eq!(
        stage.px(at.x + at.width - right - 1.0, at.y),
        line,
        "before the right arc"
    );
    Ok(())
}

/// From right to left under `QDialog` the footer is mirrored, the accepting
/// button at the right, and Tab still goes from it to the rejecting one
/// (K959).
#[test]
fn qdialogs_footer_mirrors_and_keeps_its_tab_order() -> TestResult {
    let mut ltr = Stage::settled(App::new(qdialog(), Content::Form))?;
    let mut stage = Stage::settled(App::new(rtl(qdialog()), Content::Form))?;
    let (ok, cancel) = (stage.bounds("ok")?, stage.bounds("cancel")?);
    assert!(ok.x > cancel.x, "{ok:?} right of {cancel:?}");
    let (ltr_ok, ltr_cancel) = (ltr.bounds("ok")?, ltr.bounds("cancel")?);
    assert!(ltr_ok.x < ltr_cancel.x, "{ltr_ok:?} left of {ltr_cancel:?}");
    stage.focus("ok")?;
    stage.operate(focusable::focus_next::<()>())?;
    assert_eq!(stage.focused()?, ids(["cancel"]));
    Ok(())
}

/// A dialog round a text area that holds the focus closes at the first
/// Escape: the area leaves the key to it and keeps the focus, as Qt's text
/// edits do (K264).
#[test]
fn escape_in_a_text_area_dismisses_at_once() -> TestResult {
    for stays in [false, true] {
        let mut app = App::new(kde(), Content::Area);
        app.stays = stays;
        let mut stage = Stage::settled(app)?;
        stage.focus("area")?;
        assert_eq!(stage.focused()?, ids(["area"]), "precondition");
        stage.key(Named::Escape)?;
        assert_eq!(stage.log(), [Msg::Away], "stays: {stays}");
        if stays {
            assert_eq!(stage.focused()?, ids(["area"]), "the area keeps it");
        }
    }
    Ok(())
}

/// Where the theme states no text edit model (`text_area.interaction`
/// unstated, kde-breeze's other data kept), the text area takes Escape as
/// iced's `TextEditor` binds it: it gives up the focus and, as iced's
/// editor does not capture that key (iced_widget 0.14.2
/// `src/text_editor.rs`, `update`), the dialog round it closes too.
#[test]
fn escape_in_a_text_area_with_no_interaction_stated_is_iceds() -> TestResult {
    let mut r = kde();
    r.text_area.interaction = None;
    let mut app = App::new(r, Content::Area);
    app.stays = true;
    let mut stage = Stage::settled(app)?;
    stage.focus("area")?;
    assert_eq!(stage.focused()?, ids(["area"]), "precondition");
    stage.key(Named::Escape)?;
    assert_eq!(stage.log(), [Msg::Away]);
    assert_ne!(stage.focused()?, ids(["area"]), "the area gave it up");
    Ok(())
}

/// Only a press and a release both outside dismiss.
#[test]
fn a_press_inside_released_outside_does_not() -> TestResult {
    let mut stage = Stage::settled(App::new(kde(), Content::Box(200.0, 40.0)))?;
    let inside = panel(&mut stage)?.center();
    for (press, release) in [(inside, AWAY), (AWAY, inside)] {
        stage.press(press)?;
        stage.release(release)?;
        assert_eq!(stage.log(), [], "{press:?} to {release:?}");
    }
    Ok(())
}

/// From right to left the buttons stand at the left, the first one
/// rightmost, the close button at the title's left; Tab still goes from the
/// first button to the second.
#[test]
fn the_footer_and_the_close_button_mirror_under_rtl() -> TestResult {
    if let Some(ran) = in_close_icons_child(
        "widgets::dialog::tests::the_footer_and_the_close_button_mirror_under_rtl",
    ) {
        return ran;
    }
    let context = ThemeContext::light().with_direction(Direction::Rtl);
    let rtl = Model::preset(Preset::KdeBreeze).resolve(&context);
    let mut ltr = Stage::settled(App::new(kde(), Content::Box(300.0, 40.0)))?;
    let mut stage = Stage::settled(App::new(rtl, Content::Box(300.0, 40.0)))?;
    let at = panel(&mut stage)?;
    assert_eq!(panel(&mut ltr)?, at);
    for id in ["ok", "cancel"] {
        let (left, right) = (ltr.bounds(id)?, stage.bounds(id)?);
        assert!(
            (at.x + at.width - left.x - left.width - (right.x - at.x)).abs() < 0.01,
            "{id}: {left:?} and {right:?}"
        );
    }
    stage.focus("ok")?;
    stage.operate(focusable::focus_next::<()>())?;
    assert_eq!(stage.focused()?, ids(["cancel"]));
    // The title's ink is in the panel's right half, the close button answers
    // at its left.
    let fill = panel_fill(&stage.app.r)?;
    let inked = |stage: &Stage, from: f32, to: f32| {
        (from as usize..to as usize)
            .any(|x| (10..30).any(|y| stage.px(x as f32, at.y + y as f32) != fill))
    };
    let right = at.x + at.width;
    assert!(inked(&stage, right - 40.0, right - 4.0), "the title");
    assert!(inked(&ltr, at.x + 4.0, at.x + 40.0), "the title");
    // K246: each as far from the other edge, the close button's ink to the
    // pixel, the title's within the 2 its letters' edges allow.
    let ends = |stage: &Stage| {
        let header = |x: usize| (10..30).any(|y| stage.px(x as f32, at.y + y as f32) != fill);
        let columns: Vec<usize> = (at.x as usize + 1..right as usize - 1)
            .filter(|&x| header(x))
            .collect();
        let first = columns.first().map(|x| *x as f32 - at.x);
        let last = columns.last().map(|x| right - 1.0 - *x as f32);
        first.zip(last)
    };
    let (Some((title, close)), Some((turned_close, turned_title))) = (ends(&ltr), ends(&stage))
    else {
        return Err("no header ink".into());
    };
    assert_eq!(turned_close, close, "the close button");
    assert!(
        (turned_title - title).abs() <= 2.0,
        "the title: {title}, {turned_title}"
    );
    stage.click(Point::new(at.x + 18.0, at.y + 20.0))?;
    assert_eq!(stage.log(), [Msg::Away]);
    Ok(())
}

/// Enter that no control takes presses the accepting button, once; a
/// control that takes Enter or Space keeps it: a button in the content
/// presses itself and a field types its space.
#[test]
fn enter_goes_to_the_control_first() -> TestResult {
    let mut app = App::new(qdialog(), Content::Form);
    app.stays = true;
    let mut stage = Stage::settled(app)?;
    stage.send(&[named(Named::Enter), named(Named::Enter)])?;
    stage.frame(1010)?;
    stage.frame(1020)?;
    assert_eq!(stage.log(), [Msg::Ok], "no control focused");

    for (id, want) in [("inner", Msg::Inner), ("cancel", Msg::Cancel)] {
        stage.focus(id)?;
        stage.key(Named::Enter)?;
        stage.frame(1030)?;
        assert_eq!(stage.log(), [want], "{id}");
    }

    stage.focus("field")?;
    let space = key_event(keyboard::Key::Named(Named::Space), Some(" "), false);
    stage.send(&[space])?;
    stage.frame(1040)?;
    assert_eq!(stage.log(), [Msg::Typed(" ".to_owned())]);
    stage.key(Named::Enter)?;
    stage.frame(1050)?;
    assert_eq!(stage.log(), [Msg::Ok], "a field that takes no Enter");
    for modifiers in [keyboard::Modifiers::SHIFT, keyboard::Modifiers::ALT] {
        let modified = held_key(keyboard::Key::Named(Named::Enter), None, false, modifiers);
        stage.send(&[modified])?;
        stage.frame(1060)?;
        assert_eq!(stage.log(), [], "{modifiers:?}");
    }
    Ok(())
}

/// The press of Enter, Return or the keypad's (`keypad`), with `modifiers`.
fn enter(keypad: bool, modifiers: keyboard::Modifiers) -> Event {
    let (code, location) = if keypad {
        (keyboard::key::Code::NumpadEnter, keyboard::Location::Numpad)
    } else {
        (keyboard::key::Code::Enter, keyboard::Location::Standard)
    };
    Event::Keyboard(keyboard::Event::KeyPressed {
        key: keyboard::Key::Named(Named::Enter),
        modified_key: keyboard::Key::Named(Named::Enter),
        physical_key: keyboard::key::Physical::Code(code),
        location,
        modifiers,
        text: None,
        repeat: false,
    })
}

/// A dialog whose content is a field that submits, `id` "field", over the
/// window of `app`, with OK and Cancel.
fn submitting(app: &App) -> Mapped<View<'_>> {
    let r = &app.r;
    let field = TextField::new(r, "", &app.typed)?
        .width(120.0)
        .on_input(Msg::Typed)
        .on_submit(Msg::Submitted)
        .id("field");
    let button = |kind, label, message, id| {
        Mapped::Ok(
            Button::new(r, kind, text(label))?
                .on_press_maybe(Some(message))
                .id(id),
        )
    };
    Ok(Dialog::new(r, app.window()?, field)?
        .footer([
            button(ButtonKind::Default, "OK", Msg::Ok, "ok")?,
            button(ButtonKind::Plain, "Cancel", Msg::Cancel, "cancel")?,
        ])
        .on_dismiss(Msg::Away)
        .open(app.open)
        .into())
}

/// K586 and K234: Return and the keypad's Enter in a dialog's line field
/// send its submit, then press the accepting button; Shift+Return sends the
/// submit alone, and the dialog stays.
#[test]
fn return_in_a_line_field_submits_then_accepts() -> TestResult {
    let cases = [
        ("Return", false, keyboard::Modifiers::empty(), true),
        ("keypad Enter", true, keyboard::Modifiers::empty(), true),
        ("Shift+Return", false, keyboard::Modifiers::SHIFT, false),
        (
            "Shift+keypad Enter",
            true,
            keyboard::Modifiers::SHIFT,
            false,
        ),
    ];
    for (what, keypad, modifiers, accepts) in cases {
        let mut app = App::new(qdialog(), Content::Form);
        app.stays = true;
        let mut stage = Stage::of(app, submitting)?;
        stage.frame(0)?;
        stage.frame(1000)?;
        stage.focus("field")?;
        stage.send(&[enter(keypad, modifiers)])?;
        stage.frame(1010)?;
        let want: &[Msg] = if accepts {
            &[Msg::Submitted, Msg::Ok]
        } else {
            &[Msg::Submitted]
        };
        assert_eq!(stage.log(), want, "{what}");
        assert_eq!(stage.focused()?, ids(["field"]), "{what}");
    }
    Ok(())
}

/// Where the theme states no `input.interaction`, a line field's Enter is
/// iced's `TextInput`'s: Return and Shift+Return send the submit and keep
/// the key, so the dialog presses no button.
#[test]
fn without_the_line_edits_rule_enter_stays_in_the_field() -> TestResult {
    for modifiers in [keyboard::Modifiers::empty(), keyboard::Modifiers::SHIFT] {
        let mut r = kde();
        r.input.interaction = None;
        let mut app = App::new(r, Content::Form);
        app.stays = true;
        let mut stage = Stage::of(app, submitting)?;
        stage.frame(0)?;
        stage.frame(1000)?;
        stage.focus("field")?;
        stage.send(&[enter(false, modifiers)])?;
        stage.frame(1010)?;
        assert_eq!(stage.log(), [Msg::Submitted], "{modifiers:?}");
    }
    Ok(())
}

/// Review 38, minor 4: Enter with a modifier K585 and K586 did not measure
/// (Alt, Ctrl and Shift together) is iced's field's own, as before the
/// connector passed Enter on: it sends the submit and keeps the key, so
/// the dialog presses no button.
#[test]
fn an_unmeasured_enter_stays_iceds_fields() -> TestResult {
    use keyboard::Modifiers;
    for modifiers in [Modifiers::ALT, Modifiers::CTRL | Modifiers::SHIFT] {
        let mut app = App::new(kde(), Content::Form);
        app.stays = true;
        let mut stage = Stage::of(app, submitting)?;
        stage.frame(0)?;
        stage.frame(1000)?;
        stage.focus("field")?;
        stage.send(&[enter(false, modifiers)])?;
        stage.frame(1010)?;
        assert_eq!(stage.log(), [Msg::Submitted], "{modifiers:?}");
    }
    Ok(())
}

/// K585: Ctrl+Return and Ctrl+keypad Enter press the accepting button from
/// a line field and from a text area, which gets no new line; Ctrl+Return
/// reaches no control, so the line field sends no submit, while
/// Ctrl+keypad Enter goes to the field first, which sends it.
#[test]
fn ctrl_return_accepts_from_every_field() -> TestResult {
    let ctrl = keyboard::Modifiers::CTRL;
    for (keypad, submits) in [(false, false), (true, true)] {
        let mut app = App::new(qdialog(), Content::Form);
        app.stays = true;
        let mut stage = Stage::of(app, submitting)?;
        stage.frame(0)?;
        stage.frame(1000)?;
        stage.focus("field")?;
        stage.send(&[typed("x")])?;
        let _ = stage.log();
        stage.send(&[enter(keypad, ctrl)])?;
        stage.frame(1010)?;
        let want: &[Msg] = if submits {
            &[Msg::Submitted, Msg::Ok]
        } else {
            &[Msg::Ok]
        };
        assert_eq!(stage.log(), want, "the line field, keypad {keypad}");

        let mut app = App::new(qdialog(), Content::Area);
        app.stays = true;
        let mut stage = Stage::settled(app)?;
        assert_eq!(stage.focused()?, ids(["area"]), "precondition");
        let before = stage.app.area.text();
        stage.send(&[enter(keypad, ctrl)])?;
        stage.frame(1010)?;
        assert_eq!(stage.log(), [Msg::Ok], "the area, keypad {keypad}");
        assert_eq!(
            stage.app.area.text(),
            before,
            "keypad {keypad}: no new line"
        );
    }
    Ok(())
}

/// K584: Return, the keypad's Enter and Shift+Return in a dialog's text
/// area are the area's, a new line at the caret, twice for two presses
/// ("hello" becomes "hello\n", then "hello\n\n"); the dialog stays open and
/// no button is pressed. Qt tells Shift+Return's line break from a new
/// paragraph, which a plain text reads alike; iced's area has no paragraphs.
#[test]
fn return_in_a_text_area_starts_a_line() -> TestResult {
    let cases = [
        ("Return", false, keyboard::Modifiers::empty()),
        ("keypad Enter", true, keyboard::Modifiers::empty()),
        ("Shift+Return", false, keyboard::Modifiers::SHIFT),
    ];
    for (what, keypad, modifiers) in cases {
        let mut app = App::new(kde(), Content::Area);
        app.area = iced_widget::text_editor::Content::with_text("hello");
        let mut stage = Stage::settled(app)?;
        stage.focus("area")?;
        stage
            .app
            .area
            .perform(iced_widget::text_editor::Action::Move(
                iced_widget::text_editor::Motion::DocumentEnd,
            ));
        for (press, text) in [(1, "hello\n"), (2, "hello\n\n")] {
            stage.send(&[enter(keypad, modifiers)])?;
            stage.frame(1000 + press * 10)?;
            assert!(
                stage.log().iter().all(|msg| matches!(msg, Msg::Edited(_))),
                "{what}, press {press}: the area's alone"
            );
            assert_eq!(stage.app.area.text(), text, "{what}, press {press}");
            assert!(stage.app.open, "{what}, press {press}");
        }
    }
    Ok(())
}

/// K582: Escape with the focus in a dialog's line field closes the dialog
/// at the first press, the field empty, its caret at 3, or characters 2 to
/// 7 selected; the field keeps the focus, its text, caret and selection.
#[test]
fn escape_in_a_line_field_dismisses_at_once() -> TestResult {
    let field = || widget::Id::new("field");
    type Place = fn(widget::Id) -> Box<dyn Operation>;
    let cases: [(&str, &str, Place, &str); 3] = [
        (
            "empty",
            "",
            |id| Box::new(operation::text_input::move_cursor_to_end::<()>(id)),
            "X",
        ),
        (
            "the caret at 3",
            "hello world",
            |id| Box::new(operation::text_input::move_cursor_to::<()>(id, 3)),
            "helXlo world",
        ),
        (
            "2 to 7 selected",
            "hello world",
            |id| Box::new(operation::text_input::select_range::<()>(id, 2, 7)),
            "heXorld",
        ),
    ];
    for (what, text, place, typed_after) in cases {
        let mut app = App::new(kde(), Content::Form);
        app.stays = true;
        text.clone_into(&mut app.typed);
        let mut stage = Stage::settled(app)?;
        stage.focus("field")?;
        stage.operate(place(field()))?;
        stage.key(Named::Escape)?;
        assert_eq!(stage.log(), [Msg::Away], "{what}");
        assert_eq!(
            stage.focused()?,
            ids(["field"]),
            "{what}: the field keeps it"
        );
        stage.send(&[typed("X")])?;
        assert_eq!(
            stage.log(),
            [Msg::Typed(typed_after.to_owned())],
            "{what}: the caret and selection kept"
        );
    }
    Ok(())
}

/// The Enter that opens the dialog, or opens one again that is leaving, is
/// not the one that accepts it, nor are its repeats while it is held.
#[test]
fn the_enter_that_opens_does_not_accept() -> TestResult {
    let mut app = App::new(qdialog(), Content::Box(200.0, 40.0));
    app.open = false;
    let mut stage = Stage::settled(app)?;
    stage.focus("opener")?;
    let held = key_event(keyboard::Key::Named(Named::Enter), None, true);
    let mut ms = 1000;
    stage.key(Named::Enter)?;
    for _ in 0..4 {
        stage.send(std::slice::from_ref(&held))?;
        ms += 16;
        stage.frame(ms)?;
    }
    assert_eq!(stage.log(), [Msg::Opener]);
    assert!(stage.app.open);
    stage.key(Named::Enter)?;
    stage.frame(1100)?;
    assert_eq!(stage.log(), [Msg::Ok], "a press of its own");

    stage.frame(1150)?;
    stage.app.open = true;
    stage.send(std::slice::from_ref(&held))?;
    stage.frame(1200)?;
    assert_eq!(stage.log(), [], "the repeat as it opens again");
    Ok(())
}

/// A disabled default button is not pressed, and Enter then sends nothing.
#[test]
fn a_disabled_default_button_is_not_pressed() -> TestResult {
    fn locked(app: &App) -> Mapped<View<'_>> {
        let r = &app.r;
        let ok = Button::new(r, ButtonKind::Default, text("OK"))?.on_press_maybe(None);
        Ok(Dialog::new(r, app.window()?, app.body()?)?
            .footer([ok])
            .into())
    }
    let mut stage = Stage::of(App::new(kde(), Content::Box(200.0, 40.0)), locked)?;
    stage.frame(0)?;
    stage.frame(1000)?;
    stage.key(Named::Enter)?;
    stage.frame(1010)?;
    assert_eq!(stage.log(), []);
    Ok(())
}

/// A list opened in the dialog is drawn above the panel and takes the
/// clicks it shows; Escape and a press outside close the list alone.
#[test]
fn an_open_list_is_the_dialogs_own() -> TestResult {
    let mut app = App::new(kde(), Content::List);
    app.stays = true;
    let mut stage = Stage::settled(app)?;
    let closed = stage.shot.clone();
    let field = stage.bounds("list")?;
    let mut ms = 1000;
    let mut frames = |stage: &mut Stage| {
        ms += 1000;
        stage.frame(ms)?;
        stage.frame(ms + 900)
    };
    let mut open = |stage: &mut Stage| {
        stage.click(field.center())?;
        frames(stage)
    };
    let at = panel(&mut stage)?;
    let under = Point::new(field.center_x(), field.y + field.height + 12.0);
    let below = Point::new(field.center_x(), at.y + at.height + 6.0);

    open(&mut stage)?;
    assert_ne!(stage.shot, closed, "the list is drawn");
    assert_eq!(stage.log(), []);
    stage.key(Named::Escape)?;
    stage.cursor = mouse::Cursor::Unavailable;
    open(&mut stage)?;
    stage.key(Named::Escape)?;
    assert_eq!(stage.log(), [], "Escape closes the list");
    stage.key(Named::Escape)?;
    assert_eq!(stage.log(), [Msg::Away], "and then the dialog");

    open(&mut stage)?;
    stage.click(AWAY)?;
    assert_eq!(stage.log(), [], "a press outside closes the list");
    stage.click(AWAY)?;
    assert_eq!(stage.log(), [Msg::Away], "and then the dialog");

    open(&mut stage)?;
    // Its last row hangs over the panel's foot.
    let hit = [under, below];
    stage.click(hit[0])?;
    let picked = stage.log();
    assert!(
        matches!(picked.as_slice(), [Msg::Picked(_)]),
        "{picked:?}, the list at {field:?} in {at:?}"
    );
    Ok(())
}

/// A click outside the panel dismisses the dialog once an option was picked
/// in a list of it, also while the list leaves, and while a footer button's
/// tooltip stands, lingers or fades.
#[test]
fn a_click_outside_dismisses_after_a_list_and_beside_a_tooltip() -> TestResult {
    fn tipped(app: &App) -> Mapped<View<'_>> {
        let r = &app.r;
        let ok = Button::new(r, ButtonKind::Default, text("OK"))?
            .on_press_maybe(Some(Msg::Ok))
            .id("ok");
        let position = iced_widget::tooltip::Position::Bottom;
        let ok = crate::widgets::Tooltip::new(r, ok, "Accepts", position)?.id("tip");
        Ok(Dialog::new(r, app.window()?, app.body()?)?
            .footer([ok])
            .on_dismiss(Msg::Away)
            .open(app.open)
            .id(app.id)
            .into())
    }
    // Picked, the list gone, half gone, or the dialog opened anew
    // meanwhile.
    for (wait, anew) in [(2_000, false), (100, false), (2_000, true)] {
        let mut r = dark();
        r.combo_box.list_exit_transition = r.dialog.exit_transition;
        assert_eq!(r.dialog.exit_transition.map(|t| t.duration_ms), Some(200));
        let mut app = App::new(r, Content::List);
        app.stays = true;
        let mut stage = Stage::settled(app)?;
        let field = stage.bounds("list")?;
        stage.click(field.center())?;
        stage.frame(2_000)?;
        stage.frame(3_000)?;
        let row = Point::new(field.center_x(), field.y + field.height + 12.0);
        stage.click(row)?;
        assert!(matches!(stage.log().as_slice(), [Msg::Picked(_)]));
        stage.frame(4_000)?;
        stage.frame(4_000 + wait)?;
        assert_eq!(stage.redraw, wait < 200, "the list on its way out");
        if anew {
            stage.app.open = false;
            stage.frame(7_000)?;
            stage.frame(8_000)?;
            stage.app.open = true;
            stage.frame(9_000)?;
            stage.frame(10_000)?;
        }
        stage.click(AWAY)?;
        assert_eq!(stage.log(), [Msg::Away], "{wait} ms after, {anew}");
    }

    for (left, what) in [
        (None, "stands"),
        (Some(100), "lingers"),
        (Some(500), "fades"),
    ] {
        let app = App::new(dark(), Content::Box(200.0, 40.0));
        let mut stage = Stage::of(app, tipped)?;
        stage.frame(0)?;
        stage.frame(1_000)?;
        let ok = stage.bounds("ok")?.center();
        stage.move_to(ok)?;
        for ms in [2_000, 2_700, 3_500] {
            stage.frame(ms)?;
        }
        if let Some(left) = left {
            stage.move_to(AWAY)?;
            for ms in [3_510, 3_510 + left] {
                stage.frame(ms)?;
            }
        }
        assert!(stage.bounds("tip").is_ok(), "the tooltip {what}");
        stage.click(AWAY)?;
        assert_eq!(stage.log(), [Msg::Away], "while the tooltip {what}");
    }
    Ok(())
}

/// The focus goes back to the control that had it, to the one the
/// application names as it closes the dialog, and to the one in its place
/// where it is gone.
#[test]
fn the_focus_goes_back() -> TestResult {
    let closed = |opener| -> Result<Stage, Box<dyn std::error::Error>> {
        let mut app = App::new(qdialog(), Content::Form);
        app.open = false;
        app.opener = opener;
        let mut stage = Stage::settled(app)?;
        stage.focus("window-field")?;
        stage.app.open = true;
        stage.frame(2000)?;
        stage.frame(3000)?;
        Ok(stage)
    };
    let leave = |stage: &mut Stage| -> TestResult {
        stage.app.open = false;
        stage.frame(4000)?;
        stage.frame(4100)?;
        Ok(())
    };

    let mut stage = closed(true)?;
    assert_eq!(stage.focused()?, ids(["field"]));
    stage.focus("inner")?;
    assert_eq!(
        stage.focused()?,
        ids(["inner"]),
        "where the application puts it"
    );
    leave(&mut stage)?;
    assert_eq!(stage.focused()?, ids(["window-field"]), "as it leaves");
    stage.frame(4300)?;
    assert_eq!(stage.focused()?, ids(["window-field"]), "gone");

    let mut stage = closed(true)?;
    stage.app.open = false;
    stage.focus("opener")?;
    stage.frame(4000)?;
    stage.frame(4300)?;
    assert_eq!(stage.focused()?, ids(["opener"]), "the application's word");

    let mut stage = closed(true)?;
    stage.app.opener = false;
    leave(&mut stage)?;
    stage.frame(4300)?;
    assert_eq!(
        stage.focused()?,
        ids(["window-field"]),
        "its id found again"
    );

    // The opener itself gone: the control left in its place.
    let mut app = App::new(qdialog(), Content::Form);
    app.open = false;
    let mut stage = Stage::settled(app)?;
    stage.focus("opener")?;
    stage.key(Named::Enter)?;
    stage.frame(2000)?;
    stage.app.opener = false;
    leave(&mut stage)?;
    stage.frame(4300)?;
    assert_eq!(stage.focused()?, ids(["window-field"]), "the opener gone");
    Ok(())
}

/// A dialog that takes another's place hands the focus back to the window
/// when it is gone, and starts with widgets of its own.
#[test]
fn a_dialog_after_a_dialog_gives_the_focus_back() -> TestResult {
    let mut app = App::new(qdialog(), Content::Form);
    app.open = false;
    let mut stage = Stage::settled(app)?;
    stage.focus("opener")?;
    stage.app.open = true;
    stage.frame(2000)?;
    stage.focus("inner")?;
    stage.app.id = "second";
    stage.frame(3000)?;
    assert_eq!(stage.focused()?, ids(["field"]), "its own first control");
    stage.app.open = false;
    stage.frame(4000)?;
    stage.frame(4300)?;
    assert_eq!(stage.focused()?, ids(["opener"]));
    Ok(())
}

/// A dialog over another gives the focus back to the one under it, which
/// gives it back to the window.
#[test]
fn a_dialog_over_a_dialog_gives_the_focus_back() -> TestResult {
    fn two(app: &App) -> Mapped<View<'_>> {
        let r = &app.r;
        let more = Button::new(r, ButtonKind::Plain, text("More"))?
            .on_press_maybe(Some(Msg::Inner))
            .id("more");
        let first = Dialog::new(r, app.window()?, more)?.open(app.open);
        Ok(Dialog::new(r, first, app.body()?)?
            .open(app.title == "both")
            .into())
    }
    let mut app = App::new(qdialog(), Content::Form);
    app.open = false;
    let mut stage = Stage::of(app, two)?;
    stage.frame(0)?;
    stage.focus("opener")?;
    stage.app.open = true;
    stage.frame(1000)?;
    stage.focus("more")?;
    stage.app.title = "both";
    stage.frame(2000)?;
    stage.frame(2500)?;
    assert_eq!(stage.focused()?, ids(["field"]));
    stage.app.title = "one";
    stage.frame(3000)?;
    stage.frame(3300)?;
    assert_eq!(stage.focused()?, ids(["more"]));
    stage.app.open = false;
    stage.frame(4000)?;
    stage.frame(4300)?;
    assert_eq!(stage.focused()?, ids(["opener"]));

    // Both closed at once.
    stage.app.open = true;
    stage.frame(5000)?;
    stage.focus("more")?;
    stage.app.title = "both";
    stage.frame(6000)?;
    stage.frame(6500)?;
    stage.app.title = "one";
    stage.app.open = false;
    stage.frame(7000)?;
    stage.frame(7300)?;
    assert_eq!(stage.focused()?, ids(["opener"]), "both at once");
    Ok(())
}

/// A dialog that closes under an open one leaves the window without the
/// focus, which the window gets when the upper one is gone.
#[test]
fn a_dialog_closing_under_another_gives_the_focus_after_it() -> TestResult {
    fn two(app: &App) -> Mapped<View<'_>> {
        let r = &app.r;
        let more = Button::new(r, ButtonKind::Plain, text("More"))?
            .on_press_maybe(Some(Msg::Inner))
            .id("more");
        let lower = Dialog::new(r, app.window()?, more)?.open(app.title == "lower");
        Ok(Dialog::new(r, lower, app.body()?)?.open(app.open).into())
    }
    let mut app = App::new(qdialog(), Content::Form);
    app.open = false;
    let mut stage = Stage::of(app, two)?;
    stage.frame(0)?;
    stage.focus("window-field")?;
    stage.app.title = "lower";
    stage.frame(1000)?;
    stage.frame(1500)?;
    stage.focus("more")?;
    stage.app.open = true;
    stage.frame(2000)?;
    stage.frame(2500)?;
    stage.app.title = "none";
    for ms in [3000, 3100, 3300, 3400] {
        stage.frame(ms)?;
        assert_eq!(stage.focused()?, ids(["field"]), "{ms} ms");
    }
    stage.focus("inner")?;
    stage.frame(3500)?;
    assert_eq!(stage.focused()?, ids(["inner"]), "the upper one's own");
    stage.app.open = false;
    stage.frame(4000)?;
    stage.frame(4300)?;
    assert_eq!(stage.focused()?, ids(["window-field"]));
    Ok(())
}

/// A window of one field that holds `typed`, its caret or selection put by
/// `select`, and then a dialog without a control open over it.
fn noted(
    typed: &str,
    select: impl Fn(&mut Stage) -> Mapped<()>,
) -> Result<Stage, Box<dyn std::error::Error>> {
    fn view(app: &App) -> Mapped<View<'_>> {
        let r = &app.r;
        let field = TextField::new(r, "", &app.typed)?
            .width(200.0)
            .on_input(Msg::Typed)
            .id("window-field");
        let base = container(field).width(Length::Fill).height(Length::Fill);
        Ok(Dialog::new(r, base, app.body()?)?.open(app.open).into())
    }
    let mut app = App::new(kde(), Content::Box(120.0, 40.0));
    app.open = false;
    typed.clone_into(&mut app.typed);
    let mut stage = Stage::of(app, view)?;
    stage.frame(0)?;
    select(&mut stage)?;
    stage.app.open = true;
    stage.frame(1000)?;
    stage.frame(1500)?;
    assert_eq!(stage.focused()?, []);
    Ok(stage)
}

/// The character `c` typed.
fn typed(c: &str) -> Event {
    key_event(keyboard::Key::Character(c.into()), Some(c), false)
}

/// Review 55b, MINOR 1: the window under an open dialog takes no key, also
/// where its field held the focus as the dialog opened: "q" typed then
/// reaches the field not, where with no dialog open it is typed in.
#[test]
fn a_base_field_that_held_the_focus_gets_no_key_under_an_open_dialog() -> TestResult {
    let mut stage = noted("ab", |stage| stage.focus("window-field"))?;
    stage.send(&[typed("q")])?;
    let log = stage.log();
    assert!(
        !log.iter().any(|message| matches!(message, Msg::Typed(_))),
        "{log:?}"
    );
    assert_eq!(stage.app.typed, "ab");
    stage.app.open = false;
    stage.frame(3000)?;
    stage.frame(3500)?;
    assert_eq!(stage.focused()?, ids(["window-field"]), "the focus back");
    stage.send(&[typed("q")])?;
    assert!(
        stage
            .log()
            .iter()
            .any(|message| matches!(message, Msg::Typed(_))),
        "typed with the dialog closed"
    );
    Ok(())
}

/// A text field that gets the focus back has its caret where it was, its
/// selection too, and at the text's end where the text is shorter now; one
/// the application names while the dialog leaves has it at the end.
#[test]
fn a_field_gets_its_caret_back() -> TestResult {
    let field = || widget::Id::new("window-field");
    let close = |stage: &mut Stage| -> TestResult {
        stage.app.open = false;
        stage.frame(2000)?;
        stage.frame(2300)?;
        assert_eq!(stage.focused()?, ids(["window-field"]));
        stage.send(&[typed("X")])?;
        Ok(())
    };
    let at = |at: usize| {
        move |stage: &mut Stage| {
            stage.focus("window-field")?;
            stage.operate(operation::text_input::move_cursor_to::<()>(field(), at))
        }
    };

    let mut stage = noted("hello world", at(5))?;
    close(&mut stage)?;
    assert_eq!(stage.log(), [Msg::Typed("helloX world".to_owned())]);

    let mut stage = noted("hello world", |stage| {
        stage.focus("window-field")?;
        stage.operate(operation::text_input::select_range::<()>(field(), 2, 9))
    })?;
    close(&mut stage)?;
    assert_eq!(stage.log(), [Msg::Typed("heXld".to_owned())]);

    let mut stage = noted("hello world", at(8))?;
    "hi".clone_into(&mut stage.app.typed);
    close(&mut stage)?;
    assert_eq!(stage.log(), [Msg::Typed("hiX".to_owned())]);

    let mut stage = noted("hello world", |stage| {
        stage.operate(operation::text_input::move_cursor_to::<()>(field(), 5))
    })?;
    stage.app.open = false;
    stage.frame(2000)?;
    stage.focus("window-field")?;
    stage.frame(2300)?;
    stage.send(&[typed("X")])?;
    assert_eq!(stage.log(), [Msg::Typed("hello worldX".to_owned())]);
    Ok(())
}

/// A text an input method was composing in the field as the dialog opened
/// is gone with the composition's end, and the caret is where it was; what
/// is composed while the dialog is there is not the field's.
#[test]
fn a_field_loses_an_unfinished_composition() -> TestResult {
    let preedit =
        |text: &str| Event::InputMethod(input_method::Event::Preedit(text.to_owned(), None));
    let commit = |text: &str| Event::InputMethod(input_method::Event::Commit(text.to_owned()));
    let mut stage = noted("hello world", |stage| {
        stage.focus("window-field")?;
        let id = widget::Id::new("window-field");
        stage.operate(operation::text_input::move_cursor_to::<()>(id, 5))?;
        let opened = Event::InputMethod(input_method::Event::Opened);
        stage.send(&[opened, preedit("ni")])?;
        stage.frame(10)?;
        assert_eq!(stage.composed.as_deref(), Some("ni"));
        Ok(())
    })?;
    assert_eq!(stage.composed, None, "the window's field asks for none");
    stage.send(&[
        Event::InputMethod(input_method::Event::Closed),
        preedit("hao"),
        commit("好"),
    ])?;
    assert_eq!(stage.log(), []);
    stage.app.open = false;
    stage.frame(2000)?;
    stage.frame(2300)?;
    stage.frame(2310)?;
    assert_eq!(stage.composed, None, "nothing left of it");
    stage.send(&[commit("你")])?;
    assert_eq!(stage.log(), [Msg::Typed("hello你 world".to_owned())]);
    Ok(())
}

/// A root no larger than its one button: the dialog still covers the whole
/// window, in whose middle its panel stands.
#[test]
fn it_covers_the_window_of_a_small_root() -> TestResult {
    fn small(app: &App) -> Mapped<View<'_>> {
        let r = &app.r;
        let opener = Button::new(r, ButtonKind::Plain, text("Open"))?
            .on_press_maybe(Some(Msg::Opener))
            .id("opener");
        Ok(Dialog::new(r, opener, app.body()?)?
            .on_dismiss(Msg::Away)
            .open(app.open)
            .id("dialog")
            .into())
    }
    let mut stage = Stage::of(App::new(dark(), Content::Box(200.0, 80.0)), small)?;
    stage.frame(0)?;
    stage.frame(1000)?;
    let (at, size) = (panel(&mut stage)?, stage.app.size);
    assert_about(at.center_x(), size.width / 2.0);
    assert!((at.center_y() - size.height / 2.0).abs() <= 1.0, "{at:?}");
    assert!(at.width >= 200.0 && at.height >= 80.0, "{at:?}");
    for (x, y) in [(2.0, 200.0), (390.0, 2.0), (390.0, 290.0)] {
        assert_between(stage.px(x, y), [255; 3], [0; 3], 0.3, "the scrim");
    }
    stage.click(AWAY)?;
    assert_eq!(stage.log(), [Msg::Away]);
    stage.frame(2000)?;
    stage.frame(2300)?;
    assert_eq!(stage.px(390.0, 290.0), [255; 3]);
    stage.click(Point::new(10.0, 10.0))?;
    assert_eq!(stage.log(), [Msg::Opener]);
    Ok(())
}

/// Three buttons with a space that fills after the first.
fn parted(app: &App) -> Mapped<View<'_>> {
    let r = &app.r;
    let button = |label: &'static str, message| {
        Mapped::Ok(View::from(
            Button::new(r, ButtonKind::Plain, text(label))?
                .on_press_maybe(Some(message))
                .id(label),
        ))
    };
    Ok(Dialog::new(r, app.window()?, app.body()?)?
        .footer([
            button("Help", Msg::Inner)?,
            Space::new().width(Length::Fill).into(),
            button("OK", Msg::Ok)?,
            button("Cancel", Msg::Cancel)?,
        ])
        .open(app.open)
        .id("dialog")
        .into())
}

/// A space that fills parts the footer's buttons and does not widen the
/// panel.
#[test]
fn a_space_that_fills_parts_the_buttons() -> TestResult {
    let r = kde();
    let gap = r.dialog.button_gap;
    let mut stage = Stage::of(App::new(r, Content::Box(300.0, 20.0)), parted)?;
    let at = panel(&mut stage)?;
    assert_eq!(at.width, 318.0);
    let (help, ok) = (stage.bounds("Help")?, stage.bounds("OK")?);
    let cancel = stage.bounds("Cancel")?;
    assert_about(help.x, at.x + 8.0);
    assert!((cancel.x + cancel.width - (at.x + at.width - 8.0)).abs() < 0.01);
    assert!((ok.x + ok.width + gap - cancel.x).abs() < 0.01);

    stage.app.content = Content::Box(10.0, 20.0);
    let at = panel(&mut stage)?;
    let buttons = help.width + ok.width + cancel.width;
    assert_about(at.width, buttons + gap * 3.0 + 16.0);
    Ok(())
}

/// A row of roles given as Cancel, Apply, OK and Help, Help marked the
/// default where the theme states none.
fn roled(app: &App) -> Mapped<View<'_>> {
    use native_theme::DialogButtonRole as Role;
    let r = &app.r;
    let buttons = [
        DialogButton::new(Role::Reject, "Cancel").id("Cancel"),
        DialogButton::new(Role::Apply, "Apply").id("Apply"),
        DialogButton::new(Role::Accept, "OK").id("OK"),
        (DialogButton::new(Role::Help, "Help").id("Help")).default_where_unstated(true),
    ];
    Ok(Dialog::new(r, app.window()?, app.body()?)?
        .buttons(r, &buttons, Msg::Role)?
        .on_dismiss(Msg::Away)
        .open(app.open)
        .id("dialog")
        .into())
}

/// K375, K376: a row of roles under kde-breeze stands in its roles'
/// order, Help, OK, Apply, Cancel, one block at the footer's trailing end:
/// in a footer padded 8, boxes 84 wide 6 apart, the i-th from the
/// trailing end 8 + 84 + 90 i from the panel's trailing edge; from right
/// to left an exact mirror, the same widths. A press sends the button's
/// index in the application's order.
#[test]
fn a_row_of_roles_stands_in_the_theme_s_order_at_its_end() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let r = Model::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        assert_eq!(r.dialog.button_gap, 6.0);
        let mut stage = Stage::of(App::new(r, Content::Box(500.0, 20.0)), roled)?;
        stage.frame(0)?;
        stage.frame(1000)?;
        let at = panel(&mut stage)?;
        for (i, name) in ["Cancel", "Apply", "OK", "Help"].into_iter().enumerate() {
            let bounds = stage.bounds(name)?;
            assert_eq!(bounds.size(), Size::new(84.0, 34.0), "{direction:?} {name}");
            let from_end = match direction {
                Direction::Rtl => bounds.x - at.x,
                _ => at.x + at.width - bounds.x - bounds.width,
            };
            let want = 8.0 + 90.0 * i as f32;
            assert!(
                (from_end - want).abs() < 1.0,
                "{direction:?} {name}: {from_end}"
            );
        }
        let cancel = stage.bounds("Cancel")?;
        stage.click(cancel.center())?;
        assert_eq!(stage.log(), [Msg::Role(0)], "{direction:?}");
    }
    Ok(())
}

/// `dialog.button_align`: at the footer's start, its middle or its end,
/// the end where the theme names none; the start the right one from right
/// to left.
#[test]
fn a_row_of_roles_stands_where_the_theme_aligns_it() -> TestResult {
    for (align, direction) in [
        (Some(DialogButtonAlign::Start), Direction::Ltr),
        (Some(DialogButtonAlign::Start), Direction::Rtl),
        (Some(DialogButtonAlign::Center), Direction::Ltr),
        (None, Direction::Ltr),
    ] {
        let mut r = Model::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        r.dialog.button_align = align;
        let mut stage = Stage::of(App::new(r, Content::Box(500.0, 20.0)), roled)?;
        let at = panel(&mut stage)?;
        let (help, cancel) = (stage.bounds("Help")?, stage.bounds("Cancel")?);
        let (first, last) = match direction {
            Direction::Rtl => (cancel.x, help.x + help.width),
            _ => (help.x, cancel.x + cancel.width),
        };
        let (before, after) = (first - at.x, at.x + at.width - last);
        let case = format!("{align:?} {direction:?}");
        match (align, direction) {
            (Some(DialogButtonAlign::Start), Direction::Ltr) => {
                assert!((before - 8.0).abs() < 1.0, "{case}: {before}");
            }
            (Some(DialogButtonAlign::Start), _) => {
                assert!((after - 8.0).abs() < 1.0, "{case}: {after}");
            }
            (Some(DialogButtonAlign::Center), _) => {
                assert!((before - after).abs() < 1.0, "{case}: {before} {after}");
            }
            _ => assert!((after - 8.0).abs() < 1.0, "{case}: {after}"),
        }
    }
    Ok(())
}

/// The default button of a row of roles, which Enter that the focused
/// field takes not presses: none under kde-breeze (`dialog.default_button`
/// `None`, K377); the first button of the role it names (OK, the
/// accepting one, K374); the application's (Help) where it states none.
#[test]
fn a_row_of_roles_takes_the_theme_s_default_button() -> TestResult {
    use native_theme::{DialogButtonRole, DialogDefaultButton};
    let kde_default = kde().dialog.default_button;
    assert_eq!(kde_default, Some(DialogDefaultButton::None));
    for (default, want) in [
        (kde_default, Vec::new()),
        (
            Some(DialogDefaultButton::Role(DialogButtonRole::Accept)),
            vec![Msg::Role(2)],
        ),
        (
            Some(DialogDefaultButton::Role(DialogButtonRole::Yes)),
            Vec::new(),
        ),
        (None, vec![Msg::Role(3)]),
    ] {
        let mut r = qdialog();
        r.dialog.default_button = default;
        let mut stage = Stage::of(App::new(r, Content::Form), roled)?;
        stage.frame(0)?;
        stage.frame(1000)?;
        stage.focus("field")?;
        stage.key(Named::Enter)?;
        stage.frame(1010)?;
        assert_eq!(stage.log(), want, "{default:?}");
    }
    Ok(())
}

/// At text scale 2 in a narrow window the buttons that do not fit go to
/// further rows: each is as large as with room for all, inside the panel,
/// the rows at its trailing end and the gap apart, and each is pressed.
#[test]
fn buttons_that_do_not_fit_go_to_a_further_row() -> TestResult {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let context = ThemeContext::light()
            .with_direction(direction)
            .with_text_scale(2.0);
        let r = Model::preset(Preset::KdeBreeze).resolve(&context);
        let gap = r.dialog.button_gap;
        let mut app = App::new(r, Content::Box(20.0, 20.0));
        app.stays = true;
        app.size = Size::new(1000.0, 500.0);
        let mut stage = Stage::of(app, parted)?;
        let names = ["Help", "OK", "Cancel"];
        let mut whole = Vec::new();
        for name in names {
            whole.push(stage.bounds(name)?.size());
        }
        let row = whole.iter().map(|size| size.width).sum::<f32>() + gap * 3.0;
        // Room for all but the last one.
        stage.app.size.width = (row - 20.0).ceil();
        stage.frame(0)?;
        stage.frame(1000)?;
        let at = panel(&mut stage)?;
        let mut placed = Vec::new();
        for (name, size) in names.iter().zip(&whole) {
            let bounds = stage.bounds(name)?;
            assert!(
                (bounds.width - size.width).abs() < 0.01
                    && (bounds.height - size.height).abs() < 0.01,
                "{direction:?} {name}: {bounds:?}, not {size:?}"
            );
            assert!(bounds.is_within(&at), "{direction:?} {name}: {bounds:?}");
            placed.push(bounds);
        }
        let [help, ok, cancel] = placed.as_slice() else {
            return Err("three buttons".into());
        };
        assert_eq!(help.center_y(), ok.center_y());
        assert!((cancel.y - (ok.y + ok.height) - gap).abs() < 0.01);
        for last in [ok, cancel] {
            let to_edge = match direction {
                Direction::Rtl => last.x.min(help.x) - at.x,
                _ => at.x + at.width - last.x - last.width,
            };
            assert!((to_edge - 8.0).abs() < 1.0, "{direction:?}: {last:?}");
        }
        let messages = [Msg::Inner, Msg::Ok, Msg::Cancel];
        for (bounds, message) in placed.iter().zip(messages) {
            stage.click(bounds.center())?;
            assert_eq!(stage.log(), [message], "{direction:?}");
        }
    }
    Ok(())
}

/// Content that changes its size moves the panel's edge in that frame, at
/// its whole opacity, and leaves the focus where it is.
#[test]
fn a_wider_content_neither_blinks_nor_takes_the_focus() -> TestResult {
    let mut stage = Stage::settled(App::new(dark(), Content::Form))?;
    let fill = panel_fill(&stage.app.r)?;
    stage.focus("field")?;
    let before = panel(&mut stage)?;
    stage.app.title = "A title that is wider than the two buttons are";
    stage.frame(1010)?;
    let at = panel(&mut stage)?;
    assert!(at.width > before.width);
    assert!(!stage.redraw || stage.focused()? == ids(["field"]));
    assert_panel(
        &stage,
        (at.x + 4.0, at.y + at.height - 20.0),
        fill,
        1.0,
        "its new edge",
    );
    assert_eq!(stage.focused()?, ids(["field"]));
    stage.send(&[key_event(
        keyboard::Key::Character("a".into()),
        Some("a"),
        false,
    )])?;
    assert_eq!(stage.log(), [Msg::Typed("a".to_owned())]);
    Ok(())
}

/// Under `QDialog` a dialog opens with the focus on its first control, on
/// the accepting button where that one is a push button, wherever it stands
/// among the others, and on the close button where it is the only one;
/// without a control nothing has the focus, the window's neither.
#[test]
fn a_dialog_opens_on_its_first_control_or_the_accepting_button() -> TestResult {
    if let Some(ran) = in_close_icons_child(
        "widgets::dialog::tests::a_dialog_opens_on_its_first_control_or_the_accepting_button",
    ) {
        return ran;
    }
    fn turned(app: &App) -> Mapped<View<'_>> {
        let r = &app.r;
        let cancel = Button::new(r, ButtonKind::Plain, text("Cancel"))?
            .on_press_maybe(Some(Msg::Cancel))
            .id("cancel");
        let ok = Button::new(r, ButtonKind::Default, text("OK"))?
            .on_press_maybe(Some(Msg::Ok))
            .id("ok");
        Ok(Dialog::new(r, app.window()?, app.body()?)?
            .footer([cancel, ok])
            .on_dismiss(Msg::Away)
            .open(app.open)
            .into())
    }
    fn closable(app: &App) -> Mapped<View<'_>> {
        Ok(Dialog::new(&app.r, app.window()?, app.body()?)?
            .on_dismiss(Msg::Away)
            .open(app.open)
            .into())
    }
    fn bare(app: &App) -> Mapped<View<'_>> {
        Ok(Dialog::new(&app.r, app.window()?, app.body()?)?
            .open(app.open)
            .into())
    }
    const BOX: Content = Content::Box(200.0, 40.0);
    type Case = (
        fn(&App) -> Mapped<View<'_>>,
        Content,
        &'static [&'static str],
    );
    let cases: [Case; 6] = [
        (App::view, Content::Form, &["field"]),
        (App::view, Content::List, &["list"]),
        (App::view, BOX, &["ok"]),
        (turned, BOX, &["ok"]),
        (closable, BOX, &["unnamed"]),
        (bare, BOX, &[]),
    ];
    for (i, (view, content, want)) in cases.into_iter().enumerate() {
        let want: Vec<_> = want.iter().copied().map(widget::Id::new).collect();
        let mut app = App::new(qdialog(), content);
        app.open = false;
        let mut stage = Stage::of(app, view)?;
        stage.frame(0)?;
        stage.focus("window-field")?;
        stage.app.open = true;
        stage.frame(10)?;
        assert_eq!(stage.focused()?, want, "case {i}");
        stage.frame(1000)?;
        assert_eq!(stage.focused()?, want, "case {i}, settled");
    }
    Ok(())
}

/// The focus the application sets in the update that opens the dialog stays;
/// another dialog in its place opens with its own (`QDialog`).
#[test]
fn a_focus_the_application_sets_stays() -> TestResult {
    let mut app = App::new(qdialog(), Content::Form);
    app.open = false;
    let mut stage = Stage::settled(app)?;
    stage.app.open = true;
    stage.focus("inner")?;
    stage.frame(1010)?;
    stage.frame(2000)?;
    assert_eq!(stage.focused()?, ids(["inner"]));
    stage.app.id = "another";
    stage.frame(2010)?;
    assert_eq!(stage.focused()?, ids(["field"]));
    // Taken away from it, the focus does not come back by itself.
    stage.operate(focusable::unfocus::<()>())?;
    stage.frame(2020)?;
    assert_eq!(stage.focused()?, []);
    Ok(())
}

/// Where the control with the focus leaves the content, the focus goes where
/// the dialog would open with it.
#[test]
fn the_focus_of_a_control_that_is_gone_goes_to_the_first() -> TestResult {
    let mut stage = Stage::settled(App::new(qdialog(), Content::Form))?;
    stage.focus("inner")?;
    stage.app.content = Content::Box(200.0, 40.0);
    stage.frame(1010)?;
    assert_eq!(stage.focused()?, ids(["ok"]));
    stage.focus("cancel")?;
    stage.app.content = Content::Form;
    stage.frame(1020)?;
    assert_eq!(stage.focused()?, ids(["cancel"]), "it is still there");
    Ok(())
}

/// The panel is as much wider as the scroll bar beside its content takes,
/// so that the content keeps its own width: where it is higher than the
/// window, and where it is higher only than what the title leaves.
#[test]
fn a_content_that_scrolls_keeps_its_width_beside_the_bar() -> TestResult {
    fn tall(app: &App) -> Mapped<View<'_>> {
        let Content::Box(_, height) = app.content else {
            return app.view();
        };
        let line = container(text("A line wider than the title is")).id("line");
        let body = column![line, Space::new().height(height)];
        Ok(Dialog::new(&app.r, app.window()?, body)?
            .title(app.title)
            .id(app.id)
            .into())
    }
    let mut stage = Stage::of(App::new(kde(), Content::Box(0.0, 20.0)), tall)?;
    let (low, line) = (panel(&mut stage)?, stage.bounds("line")?);
    let [bar, _] = *crate::widgets::scroll::scroll_look(&stage.app.r, WidgetState::NONE)?.bars;
    let [groove, ..] = bar.at_rest();
    assert!(groove > 0.0, "precondition");
    for height in [240.0, 600.0] {
        stage.app.content = Content::Box(0.0, height);
        let at = panel(&mut stage)?;
        assert_eq!(stage.bounds("line")?.size(), line.size(), "{height}");
        assert_eq!(at.height, 284.0, "{height}: it scrolls");
        assert_about(at.width, low.width + groove);
    }
    Ok(())
}

/// Under every preset, and one that states nothing of a dialog's look, the
/// dialog is drawn, holds its panel inside the window and is dismissed by
/// Escape where the theme states a `dialog.interaction`.
#[test]
fn every_preset_has_a_dialog() -> TestResult {
    let mut themes = vec![("unstated".to_owned(), unstated())];
    for preset in Preset::ALL {
        for context in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Model::preset(*preset).resolve(&context);
            themes.push((format!("{preset:?}"), r));
        }
    }
    for (what, r) in themes {
        // Without a fill the window shows behind the content.
        let fill = match crate::fill_of(&r.dialog.panel, "dialog.panel")? {
            Some(fill) => bytes(fill),
            None if what == "unstated" => [255; 3],
            None => return Err(format!("{what}: no fill").into()),
        };
        let iced_escape = r.input.interaction.is_none();
        let ruled = r.dialog.interaction.is_some();
        let mut stage = Stage::settled(App::new(r, Content::Form))?;
        let at = panel(&mut stage)?;
        assert!(
            Rectangle::with_size(stage.app.size).contains(at.position())
                && at.width >= 120.0
                && at.height > 40.0,
            "{what}: {at:?}"
        );
        let inner = stage.bounds("inner")?;
        let beside = stage.px(inner.x + 118.0, inner.center_y());
        assert_between(beside, fill, fill, 1.0, &what);
        stage.focus("field")?;
        if iced_escape {
            // iced's own field takes the first Escape and gives up the
            // focus; Qt's passes it on (K264), where the theme states so.
            stage.key(Named::Escape)?;
            assert_eq!(stage.log(), [], "{what}: the field's Escape");
        }
        stage.key(Named::Escape)?;
        // Escape is the dialog's only under a stated `dialog.interaction`.
        let want = if ruled { vec![Msg::Away] } else { Vec::new() };
        assert_eq!(stage.log(), want, "{what}");
    }
    Ok(())
}

/// kde-breeze with nothing stated of a dialog, nor of what covers the
/// window behind it.
fn unstated() -> ResolvedTheme {
    let mut r = kde();
    r.colors.scrim = None;
    let d = &mut r.dialog;
    d.button_order = None;
    d.entrance = None;
    d.entrance_distance = None;
    d.entrance_transition = None;
    d.exit_transition = None;
    d.window_margin = None;
    d.width_from_content = None;
    d.placement = None;
    d.button_icons = None;
    d.header_padding = None;
    d.footer_padding = None;
    d.area_line = None;
    d.close_button = None;
    d.panel = native_theme::PartStyle::default();
    d.title = native_theme::TextStyle::default();
    d.body = native_theme::TextStyle::default();
    r
}

/// The accepting and the cancelling button's icon by the names `dialog-ok`
/// and `dialog-cancel`, where the theme states that they carry icons and
/// its icon theme has them; never an icon of another name.
#[cfg(all(target_os = "linux", feature = "system-icons"))]
#[test]
fn dialog_button_icons_by_name_or_none() -> std::io::Result<()> {
    use crate::icon_fixture::{self, Child};
    const NAME: &str = "widgets::dialog::tests::dialog_button_icons_by_name_or_none";
    const OK: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M1 1h14v14H1z"/></svg>"#;
    const NO: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><path d="M2 2h12v12H2z"/></svg>"#;
    if icon_fixture::in_child() {
        let svg = |r: &ResolvedTheme, accept: bool| {
            let handle = dialog_button_icon(r, accept).ok().flatten()?;
            match handle.data() {
                svg::Data::Bytes(bytes) => String::from_utf8(bytes.to_vec()).ok(),
                svg::Data::Path(_) => None,
            }
        };
        let mut r = kde();
        r.icons.theme = Some("both".into());
        assert_eq!(svg(&r, true).as_deref(), Some(OK));
        assert_eq!(svg(&r, false).as_deref(), Some(NO));
        r.icons.theme = Some("one".into());
        assert_eq!(svg(&r, true).as_deref(), Some(OK));
        assert_eq!(svg(&r, false), None);
        r.icons.theme = Some("both".into());
        for stated in [None, Some(false)] {
            r.dialog.button_icons = stated;
            assert_eq!(svg(&r, true), None, "{stated:?}");
        }
        r.dialog.button_icons = Some(true);
        r.icons.set = IconSet::Material;
        assert_eq!(svg(&r, true), None);
        return Ok(());
    }
    icon_fixture::run(NAME, Child::kde("both"), |icons| {
        icon_fixture::write_scalable_theme(
            icons,
            "both",
            &[("dialog-ok", OK), ("dialog-cancel", NO)],
        )?;
        icon_fixture::write_scalable_theme(icons, "one", &[("dialog-ok", OK)])
    })
}
