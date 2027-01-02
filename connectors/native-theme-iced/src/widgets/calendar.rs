//! `iced_aw`'s date picker laid by the theme's direction: [`date_picker`].
//!
//! Requires the `iced_aw` feature.

use iced_aw::DatePicker;
use iced_core::layout::{self, Layout};
use iced_core::widget::{Operation, Tree, tree};
use iced_core::{
    Clipboard, Element, Event, Length, Point, Rectangle, Shell, Size, Theme, Vector, Widget,
    keyboard, mouse, overlay, renderer, touch,
};
use iced_widget::Renderer;
use native_theme::{
    CalendarDay, CalendarInteraction, CalendarQuery, Direction, PartStated, PartStyle,
    ResolvedTheme, TextStated, TextStyle, WidgetState,
};

use super::appear::{Appear, Comings};
use super::text_field::state_mut;
use crate::Unmapped;
use fading::Fading;

mod fading;

/// `picker` laid by the direction of `r`: from right to left its calendar
/// is its left-to-right self mirrored, every part at x' = W − x − w in the
/// calendar W wide, as KDE's date picker (kde-more.md K327 at 1 and 2,
/// K357 at 1.25 and 1.5: every part mirrored), the weekdays from the
/// right, the month's and the year's rows changing places, the OK and
/// Cancel buttons too. The arrow buttons keep their pictures and change
/// places with their meaning, as KDE's (K235, K327): the ◀ at the left end
/// of each row goes to the next month or year, the ▶ at the right end to
/// the previous. The arrow keys are not mirrored: Left is the day before,
/// as from left to right (K235). Left to right `picker` as it is.
///
/// Where the theme states `calendar.interaction` `KDatePicker`
/// (kde-breeze), the day table with the focus takes KDE's keys besides
/// `iced_aw`'s arrows, which are KDE's already (K235): Minus is the day
/// before and Plus the day after, the keypad's too, N today, Return and the
/// keypad's Enter keep the date and report it chosen, as the OK button
/// does, and Page Up, Page Down, Home and End do nothing, with Shift, Ctrl
/// or Alt or without (K925); at the release of a press on one of the
/// arrows, KDE's navigation tool buttons, the focus goes to the day table
/// (K272, K330).
/// The table has the focus where `iced_aw` gives it: a press on it, the
/// pointer over it or Tab. `iced_aw`'s calendar has no month's menu, so
/// K927 and K945 to K947 have nothing to run on, and no year's field. Where
/// the theme states none, `iced_aw`'s own keys.
///
/// The calendar fades in over `calendar.popup`'s transition where the theme
/// states one (kde-breeze, K859): what [`crate::styles::aw::date_picker`]
/// gives it, its buttons, and what another style reads from its theme. A
/// colour another style sets itself is there whole from the first frame. It
/// closes at once: `iced_aw` 0.14.1 makes its calendar only while its picker
/// shows it (`src/widget/date_picker.rs`, `overlay`), from a style and a
/// size the picker keeps to itself, so nothing is left to draw along
/// `menu.exit_transition`, and [`transitions_unmapped`] names that.
///
/// [`transitions_unmapped`]: crate::widgets::transitions_unmapped
///
/// Requires the `iced_aw` feature.
pub fn date_picker<'a, Message>(
    r: &ResolvedTheme,
    picker: DatePicker<'a, Message, Theme>,
) -> Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'static,
{
    Element::new(Directed {
        inner: picker.into(),
        rtl: r.context.direction == Direction::Rtl,
        kde_keys: r.calendar.interaction == Some(CalendarInteraction::KDatePicker),
        comings: Comings::calendar(r),
    })
}

/// The homes of what `r` states of a calendar's days and of its box on a
/// page that [`date_picker`] does not draw, each once. `iced_aw` 0.14.1 lays
/// its calendar itself (`src/widget/overlay/date_picker.rs`, `day_table`):
/// it draws every day as a pill that fills its cell, in one fill for every
/// day at rest, in its renderer's default font, tells no day as today, as
/// pressed or as one that cannot be chosen, and shows the calendar over the
/// window alone, never on a page. So these are not drawn:
/// `calendar.container`; of `calendar.day` a size, a line and corners in any
/// state, a fill of another month's days, and a fill of its own for a
/// pressed and for a disabled day; of `calendar.day_label` a size and a
/// weight, and a colour of its own for those two; what today has unlike
/// another day of the month; and the line over a day that cannot be chosen
/// (`calendar.refused_day_strike`). The weekdays' names it draws as the
/// days' numbers (`day_labels` there), in a day's colour at rest and in the
/// same font and size, so of `calendar.weekday_label` a size, a weight and a
/// colour that is not a day's are not drawn. The fill and the colour of a day
/// at rest, chosen and under the pointer are
/// [`crate::styles::aw::date_picker`]'s. Empty where the theme states none of
/// them.
///
/// Requires the `iced_aw` feature.
#[must_use]
pub fn calendar_days_unmapped(r: &ResolvedTheme) -> Vec<Unmapped> {
    /// A day's box and its number.
    type DayLook = (PartStyle, TextStyle);
    const STATES: [WidgetState; 5] = [
        WidgetState::NONE,
        WidgetState::SELECTED,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::DISABLED,
    ];
    let c = &r.calendar;
    let asked = |day: CalendarDay| {
        STATES.map(|state| {
            let query = CalendarQuery::from(day).state(state);
            (c.day(query), c.day_label(query))
        })
    };
    let (in_month, today) = (asked(CalendarDay::InMonth), asked(CalendarDay::Today));
    let other = asked(CalendarDay::OtherMonth);
    let days = || in_month.iter().chain(&today).chain(&other);
    let boxes = |states: &dyn Fn(&PartStyle) -> bool| days().any(|(day, _)| states(day));
    let numbers = |bit: TextStated| days().any(|(_, number)| number.stated.contains(bit));
    let differs = |of: &dyn Fn(&DayLook, &DayLook) -> bool| {
        in_month.iter().zip(&today).any(|(day, own)| of(day, own))
    };
    // What a rule states for the state itself, on a day of any kind.
    let own = |state: WidgetState, of: &dyn Fn(&DayLook) -> bool| {
        days()
            .zip(STATES.iter().cycle())
            .any(|(day, at)| *at == state && of(day))
    };
    let filled = |state| own(state, &|(day, _)| day.from_state.contains(PartStated::FILL));
    let coloured = |state| {
        own(state, &|(_, number)| {
            number.from_state.contains(TextStated::COLOR)
        })
    };
    let page = &c.container;
    let (names, day) = (&c.weekday_label, c.day_label(WidgetState::NONE));
    let names_as_days = day.stated.contains(TextStated::COLOR) && day.color == names.color;
    [
        (
            !page.stated.is_empty() || page.min_size != [None, None],
            "calendar.container",
        ),
        (
            boxes(&|day| day.min_size != [None, None]),
            "calendar.day(NONE).min_size",
        ),
        (
            boxes(&|day| day.stated.contains(PartStated::STROKE)),
            "calendar.day(NONE).stroke",
        ),
        (
            boxes(&|day| day.stated.contains(PartStated::CORNERS)),
            "calendar.day(NONE).corners",
        ),
        (
            (in_month.iter().zip(&other)).any(|((day, _), (own, _))| own.fill != day.fill),
            "calendar.day(NONE; variant=OtherMonth).fill",
        ),
        (filled(WidgetState::PRESSED), "calendar.day(PRESSED).fill"),
        (filled(WidgetState::DISABLED), "calendar.day(DISABLED).fill"),
        (
            coloured(WidgetState::PRESSED),
            "calendar.day_label(PRESSED).color",
        ),
        (
            coloured(WidgetState::DISABLED),
            "calendar.day_label(DISABLED).color",
        ),
        (
            differs(&|(day, _), (own, _)| own != day),
            "calendar.day(NONE; variant=Today)",
        ),
        (
            differs(&|(_, number), (_, own)| own != number),
            "calendar.day_label(NONE; variant=Today)",
        ),
        (
            numbers(TextStated::SIZE_PX),
            "calendar.day_label(NONE).size_px",
        ),
        (
            numbers(TextStated::WEIGHT),
            "calendar.day_label(NONE).weight",
        ),
        (
            names.stated.contains(TextStated::COLOR) && !names_as_days,
            "calendar.weekday_label.color",
        ),
        (
            names.stated.contains(TextStated::SIZE_PX),
            "calendar.weekday_label.size_px",
        ),
        (
            names.stated.contains(TextStated::WEIGHT),
            "calendar.weekday_label.weight",
        ),
        (
            c.refused_day_strike.is_some(),
            "calendar.refused_day_strike",
        ),
    ]
    .into_iter()
    .filter_map(|(is_stated, home)| is_stated.then_some(Unmapped(home)))
    .collect()
}

/// A date picker, its direction, its keys and its calendar's fade.
struct Directed<'a, Message> {
    inner: Element<'a, Message, Theme, Renderer>,
    rtl: bool,
    /// `calendar.interaction` `KDatePicker` ([`Keyed`]).
    kde_keys: bool,
    /// What the calendar comes by ([`Fading`]).
    comings: Comings,
}

/// What a date picker keeps from view to view.
#[derive(Debug, Default)]
struct Held {
    keys: Keys,
    /// How far the open calendar has come.
    appear: Appear,
}

impl<Message> Widget<Message, Theme, Renderer> for Directed<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Held>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Held::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.inner)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.inner));
    }

    fn size(&self) -> Size<Length> {
        self.inner.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.inner.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        match tree.children.first_mut() {
            Some(tree) => self.inner.as_widget_mut().layout(tree, renderer, limits),
            None => layout::Node::new(Size::ZERO),
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if let Some(tree) = tree.children.first() {
            self.inner
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(tree) = tree.children.first_mut() {
            self.inner
                .as_widget_mut()
                .operate(tree, layout, renderer, operation);
        }
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Some(tree) = tree.children.first_mut() {
            self.inner.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        tree.children
            .first()
            .map(|tree| {
                self.inner
                    .as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .unwrap_or_default()
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let rtl = self.rtl;
        let Tree {
            state, children, ..
        } = tree;
        let child = children.first_mut()?;
        let tree::State::Some(state) = state else {
            return None;
        };
        let Held { keys, appear } = state.downcast_mut::<Held>()?;
        let mut keys = self.kde_keys.then_some(keys);
        // Today, which N asked for, as the calendar is made again.
        if let Some(keys) = keys.as_deref_mut()
            && std::mem::take(&mut keys.today)
            && let Some(picker) = state_mut::<iced_aw::date_picker::State>(child)
        {
            picker.reset();
        }
        let Some(inner) =
            self.inner
                .as_widget_mut()
                .overlay(child, layout, renderer, viewport, translation)
        else {
            *appear = Appear::default();
            return None;
        };
        let inner = if rtl {
            overlay::Element::new(Box::new(Mirrored { inner }))
        } else {
            inner
        };
        let inner = match keys {
            Some(keys) => overlay::Element::new(Box::new(Keyed { inner, keys })),
            None => inner,
        };
        Some(if self.comings.enter.is_some() {
            let comings = self.comings;
            overlay::Element::new(Box::new(Fading {
                inner,
                appear,
                comings,
            }))
        } else {
            inner
        })
    }
}

/// `iced_aw`'s focus in its calendar, which it keeps to itself, as its own
/// events move it (iced_aw 0.14.1 `src/widget/overlay/date_picker.rs`:
/// `Focus`, `on_event_keyboard`, `on_event_month_year`, `on_event_days`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum AwFocus {
    #[default]
    None,
    Overlay,
    Month,
    Year,
    Day,
    Cancel,
    Submit,
}

impl AwFocus {
    /// After Tab, as `Focus::next`.
    fn next(self) -> Self {
        match self {
            Self::Overlay => Self::Month,
            Self::Month => Self::Year,
            Self::Year => Self::Day,
            Self::Day => Self::Cancel,
            Self::Cancel => Self::Submit,
            Self::Submit | Self::None => Self::Overlay,
        }
    }

    /// After Shift+Tab, as `Focus::previous`.
    fn previous(self) -> Self {
        match self {
            Self::None => Self::None,
            Self::Overlay => Self::Submit,
            Self::Month => Self::Overlay,
            Self::Year => Self::Month,
            Self::Day => Self::Year,
            Self::Cancel => Self::Day,
            Self::Submit => Self::Cancel,
        }
    }
}

/// What a date picker under `KDatePicker` keeps from view to view.
#[derive(Debug, Default)]
struct Keys {
    focus: AwFocus,
    /// Shift as `iced_aw` last took it, which it takes only with a focus.
    shift: bool,
    /// Whether N asked for today, which the picker's state takes as the
    /// calendar is made again.
    today: bool,
    /// Whether the left press went down on one of the arrows, KDE's
    /// navigation tool buttons (K330).
    on_arrow: bool,
}

/// The parts of `iced_aw`'s calendar its events go by.
struct Parts {
    month: Rectangle,
    year: Rectangle,
    /// The month's ◀ and ▶, then the year's.
    arrows: [Rectangle; 4],
    days: Rectangle,
    /// The weekdays' names' row, in the day table and on no day.
    names: Rectangle,
    submit: Rectangle,
}

impl Parts {
    /// The parts of `layout`, the calendar's (iced_aw 0.14.1
    /// `src/widget/overlay/date_picker.rs`, `update`: the calendar's column
    /// of the month's and the year's row and of the day table's parent, then
    /// the Cancel and the OK button); `None` for any other layout.
    fn of(layout: Layout<'_>) -> Option<Self> {
        let mut children = layout.children();
        let mut column = children.next()?.children();
        let submit = children.nth(1)?.bounds();
        let mut rows = column.next()?.children();
        let (month, year) = (rows.next()?, rows.next()?);
        let days = column.next()?.children().next()?;
        let names = days.children().next()?.bounds();
        let ends = |row: Layout<'_>| {
            let mut arrows = row.children();
            Some([arrows.next()?.bounds(), arrows.nth(1)?.bounds()])
        };
        let ([a, b], [c, d]) = (ends(month)?, ends(year)?);
        Some(Self {
            month: month.bounds(),
            year: year.bounds(),
            arrows: [a, b, c, d],
            days: days.bounds(),
            names,
            submit,
        })
    }
}

impl Keys {
    /// The focus `event` at `cursor` leaves `iced_aw` with, as it moves it.
    fn follow(&mut self, event: &Event, cursor: mouse::Cursor, parts: &Parts) {
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Tab),
                ..
            }) if self.focus != AwFocus::None => {
                self.focus = if self.shift {
                    self.focus.previous()
                } else {
                    self.focus.next()
                };
            }
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers))
                if self.focus != AwFocus::None =>
            {
                self.shift = modifiers.shift();
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if cursor.is_over(parts.month) {
                    self.focus = AwFocus::Month;
                }
                if cursor.is_over(parts.year) {
                    self.focus = AwFocus::Year;
                }
                if cursor.is_over(parts.days) {
                    self.focus = AwFocus::Day;
                }
                self.on_arrow = parts.arrows.iter().any(|arrow| cursor.is_over(*arrow));
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if cursor.is_over(parts.days) => {
                self.focus = AwFocus::Day;
            }
            _ => {}
        }
    }
}

/// What a key does on KDE's day table besides the arrows (K925).
enum TableKey {
    /// The day after, or the day before.
    Day {
        after: bool,
    },
    Today,
    /// Keep the date and report it chosen.
    Choose,
    /// Nothing.
    Nothing,
}

/// The [`TableKey`] of a key, `key` and `modified_key` as iced gives them,
/// whatever the modifiers.
fn table_key(key: &keyboard::Key, modified_key: &keyboard::Key) -> Option<TableKey> {
    use keyboard::key::Named;
    let is = |text: &str| {
        [key, modified_key]
            .iter()
            .any(|key| matches!(key, keyboard::Key::Character(c) if c.eq_ignore_ascii_case(text)))
    };
    match key {
        keyboard::Key::Named(Named::Enter) => Some(TableKey::Choose),
        keyboard::Key::Named(Named::PageUp | Named::PageDown | Named::Home | Named::End) => {
            Some(TableKey::Nothing)
        }
        _ if is("+") => Some(TableKey::Day { after: true }),
        _ if is("-") => Some(TableKey::Day { after: false }),
        _ if is("n") => Some(TableKey::Today),
        _ => None,
    }
}

/// A date picker's calendar under `KDatePicker` ([`date_picker`]): the
/// keys of [`TableKey`] with the focus on the day table, sent on to
/// `iced_aw` as its own (an arrow for a day, a click of the OK button for
/// Return) or kept for the next calendar (today), and the focus kept on the
/// day table at a press on an arrow where it was there, and back on it at
/// the press's release, by the pointer's way over the weekdays' names,
/// which gives it there ([`Keyed::focus_table`]).
struct Keyed<'b, Message> {
    inner: overlay::Element<'b, Message, Theme, Renderer>,
    keys: &'b mut Keys,
}

impl<Message> Keyed<'_, Message> {
    fn send(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        self.inner
            .as_overlay_mut()
            .update(event, layout, cursor, renderer, clipboard, shell);
    }

    /// Gives `iced_aw`'s day table the focus by the pointer's way over the
    /// weekdays' names, which gives it there, then back where `cursor`
    /// stands, so that the day under it is the hovered one again.
    fn focus_table(
        &mut self,
        parts: &Parts,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let names = parts.names.center();
        for position in std::iter::once(names).chain(cursor.position()) {
            let over = Event::Mouse(mouse::Event::CursorMoved { position });
            let at = mouse::Cursor::Available(position);
            self.keys.follow(&over, at, parts);
            self.send(&over, layout, at, renderer, clipboard, shell);
        }
    }
}

impl<Message> overlay::Overlay<Message, Theme, Renderer> for Keyed<'_, Message> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        self.inner.as_overlay_mut().layout(renderer, bounds)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.inner
            .as_overlay()
            .draw(renderer, theme, style, layout, cursor);
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.inner
            .as_overlay_mut()
            .operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(parts) =
            Parts::of(layout).filter(|_| is_calendar(&node_of(layout, Point::ORIGIN)))
        else {
            self.send(event, layout, cursor, renderer, clipboard, shell);
            return;
        };
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modified_key,
            modifiers,
            repeat,
            ..
        }) = event
            && self.keys.focus == AwFocus::Day
            && let Some(table) = table_key(key, modified_key)
        {
            match table {
                TableKey::Day { after } => {
                    use keyboard::key::Named;
                    let arrow = keyboard::Key::Named(if after {
                        Named::ArrowRight
                    } else {
                        Named::ArrowLeft
                    });
                    let arrow = Event::Keyboard(keyboard::Event::KeyPressed {
                        key: arrow.clone(),
                        modified_key: arrow,
                        physical_key: keyboard::key::Physical::Unidentified(
                            keyboard::key::NativeCode::Unidentified,
                        ),
                        location: keyboard::Location::Standard,
                        modifiers: *modifiers,
                        text: None,
                        repeat: *repeat,
                    });
                    self.send(&arrow, layout, cursor, renderer, clipboard, shell);
                }
                TableKey::Today => {
                    self.keys.today = true;
                    // The window makes the calendar again before the next
                    // event only where the layout is invalid (iced_runtime
                    // 0.14.0 `UserInterface::update`), so that a key in the
                    // same batch acts on today.
                    shell.invalidate_layout();
                    shell.request_redraw();
                }
                TableKey::Choose => {
                    let on_ok = mouse::Cursor::Available(parts.submit.center());
                    for click in [
                        mouse::Event::ButtonPressed(mouse::Button::Left),
                        mouse::Event::ButtonReleased(mouse::Button::Left),
                    ] {
                        let click = Event::Mouse(click);
                        self.send(&click, layout, on_ok, renderer, clipboard, shell);
                    }
                }
                TableKey::Nothing => {}
            }
            shell.capture_event();
            return;
        }
        let before = self.keys.focus;
        self.keys.follow(event, cursor, &parts);
        self.send(event, layout, cursor, renderer, clipboard, shell);
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        // A press on an arrow gives no part the focus, which stays on the
        // day table where it was there (K330); its release gives it the day
        // table (K272, K330).
        let to_table = if pressed {
            self.keys.on_arrow && before == AwFocus::Day && self.keys.focus != AwFocus::Day
        } else {
            matches!(
                event,
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                    | Event::Touch(touch::Event::FingerLifted { .. })
            ) && std::mem::take(&mut self.keys.on_arrow)
        };
        if to_table {
            self.focus_table(&parts, layout, cursor, renderer, clipboard, shell);
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.inner
            .as_overlay()
            .mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'a>(
        &'a mut self,
        layout: Layout<'a>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        self.inner.as_overlay_mut().overlay(layout, renderer)
    }

    fn index(&self) -> f32 {
        self.inner.as_overlay().index()
    }
}

/// The calendar of a date picker from right to left: `iced_aw`'s overlay,
/// which places, draws and hit-tests every part by its layout's children
/// (iced_aw 0.14.1 `src/widget/overlay/date_picker.rs`: `month_year`,
/// `day_table`, `on_event_month_year`, `on_event_days`, a day by its
/// child's place in the table), on its layout mirrored ([`mirrored`]); drawn
/// with the arrows back in their places ([`drawn`]), so that the arrow
/// drawn at the left end of a row acts as the one at its right end from
/// left to right.
struct Mirrored<'b, Message> {
    inner: overlay::Element<'b, Message, Theme, Renderer>,
}

impl<Message> overlay::Overlay<Message, Theme, Renderer> for Mirrored<'_, Message> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let node = self.inner.as_overlay_mut().layout(renderer, bounds);
        if is_calendar(&node) {
            mirrored(&node)
        } else {
            node
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let node = drawn(&node_of(layout, Point::ORIGIN));
        self.inner
            .as_overlay()
            .draw(renderer, theme, style, Layout::new(&node), cursor);
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        let node = drawn(&node_of(layout, Point::ORIGIN));
        self.inner
            .as_overlay_mut()
            .operate(Layout::new(&node), renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        self.inner
            .as_overlay_mut()
            .update(event, layout, cursor, renderer, clipboard, shell);
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.inner
            .as_overlay()
            .mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'a>(
        &'a mut self,
        layout: Layout<'a>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        self.inner.as_overlay_mut().overlay(layout, renderer)
    }

    fn index(&self) -> f32 {
        self.inner.as_overlay().index()
    }
}

/// Where the arrows of the month's and the year's rows lie in the layout of
/// `iced_aw`'s date picker: the calendar's column, its row of the two, and
/// in each of those the first and the last of its three children.
const ARROW_ROWS: [[usize; 3]; 2] = [[0, 0, 0], [0, 0, 1]];

/// Whether `node` is laid as `iced_aw`'s date picker lays its calendar:
/// the calendar's column (the month's and the year's rows, three children
/// each, and the days) and the two buttons. The picker's overlay is the
/// underlay's while the calendar is closed, which is left as it is.
fn is_calendar(node: &layout::Node) -> bool {
    let child = |node: &layout::Node, at: usize| node.children().get(at).cloned();
    let rows = |node: &layout::Node| {
        node.children().len() == 2 && node.children().iter().all(|row| row.children().len() == 3)
    };
    node.children().len() == 3
        && child(node, 0).is_some_and(|column| {
            column.children().len() == 2 && child(&column, 0).is_some_and(|row| rows(&row))
        })
}

/// `node` with its children, and theirs, mirrored in it: each at x' = W −
/// x − w in its parent W wide, `node` where it is.
fn mirrored(node: &layout::Node) -> layout::Node {
    let width = node.size().width;
    let children = node
        .children()
        .iter()
        .map(|child| {
            let bounds = child.bounds();
            mirrored(child).move_to(Point::new(width - bounds.x - bounds.width, bounds.y))
        })
        .collect();
    layout::Node::with_children(node.size(), children).move_to(node.bounds().position())
}

/// `layout` as a node, its place from `parent`'s.
fn node_of(layout: Layout<'_>, parent: Point) -> layout::Node {
    let bounds = layout.bounds();
    let children = layout
        .children()
        .map(|child| node_of(child, bounds.position()))
        .collect();
    layout::Node::with_children(bounds.size(), children)
        .move_to(Point::new(bounds.x - parent.x, bounds.y - parent.y))
}

/// The mirrored calendar `node` as it is drawn: each arrow back at its
/// side of its row ([`ARROW_ROWS`]), so that each row keeps its pictures,
/// ◀ at the left and ▶ at the right; any other node as it is.
fn drawn(node: &layout::Node) -> layout::Node {
    if !is_calendar(node) {
        return node.clone();
    }
    ARROW_ROWS
        .iter()
        .fold(node.clone(), |node, path| at_path(&node, path, &ends_back))
}

/// `node` with its descendant at `path`, child by child, turned by `turn`.
fn at_path(
    node: &layout::Node,
    path: &[usize],
    turn: &dyn Fn(&layout::Node) -> layout::Node,
) -> layout::Node {
    let Some((first, rest)) = path.split_first() else {
        return turn(node);
    };
    let children = node
        .children()
        .iter()
        .enumerate()
        .map(|(i, child)| {
            if i == *first {
                at_path(child, rest, turn)
            } else {
                child.clone()
            }
        })
        .collect();
    layout::Node::with_children(node.size(), children).move_to(node.bounds().position())
}

/// `row`, one of the month's and the year's, its first and last children
/// mirrored back in it.
fn ends_back(row: &layout::Node) -> layout::Node {
    let width = row.size().width;
    let last = row.children().len().saturating_sub(1);
    let children = row
        .children()
        .iter()
        .enumerate()
        .map(|(i, child)| {
            if i == 0 || i == last {
                let bounds = child.bounds();
                child
                    .clone()
                    .move_to(Point::new(width - bounds.x - bounds.width, bounds.y))
            } else {
                child.clone()
            }
        })
        .collect();
    layout::Node::with_children(row.size(), children).move_to(row.bounds().position())
}

#[cfg(test)]
mod tests;
