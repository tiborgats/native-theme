//! [`Checkbox`] and [`Radio`]: a check box and a radio button in the
//! theme's look that take the keyboard focus: the indicator, its mark or
//! dot and the label as `checkbox.*` and `radio.*` state them at rest,
//! hovered, pressed, focused and disabled, and the focus ring round the
//! indicator where its part states one, else round the whole control.

use std::sync::Arc;

use iced_core::layout::{self, Layout};
use iced_core::widget::operation::Focusable as _;
use iced_core::widget::{self, Operation, Tree, tree};
use iced_core::{
    Clipboard, Color, Element, Event, Length, Pixels, Rectangle, Shell, Size, Theme, Vector,
    Widget, alignment, keyboard, mouse, overlay, renderer, svg, text, touch, window,
};
use native_theme::{Corners, PartStated, PartStyle, ResolvedTheme, TextStyle, WidgetState};

use super::mark::{MarkPaint, Turn, Written};
use super::text_field::{state_mut, state_of};
use crate::focus_ring::{Focus, RingLook, key_or_pointer};
use crate::paint::{Look, paint_part};
use crate::toolkit::styles::{composite_over, faded_as_one};
use crate::{Mapped, RingHomes, part_ring_look, text_color_of, to_color};

/// A check box's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Checked {
    /// Not checked.
    Off,
    /// Checked.
    On,
    /// Half-checked: some of what it stands for is checked.
    Mixed,
}

impl Checked {
    /// The index of the state in a check box's looks.
    fn index(self) -> usize {
        match self {
            Self::Off => 0,
            Self::On => 1,
            Self::Mixed => 2,
        }
    }
}

/// Which control a [`ToggleLook`] is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Control {
    /// The check box, `checkbox.*`: off, on and mixed.
    Checkbox,
    /// The radio button, `radio.*`: not selected and selected.
    Radio,
}

impl Control {
    /// The flags each check state adds to a query, by index.
    fn checks(self) -> &'static [WidgetState] {
        match self {
            Self::Checkbox => &[
                WidgetState::NONE,
                WidgetState::CHECKED,
                WidgetState::INDETERMINATE,
            ],
            Self::Radio => &[WidgetState::NONE, WidgetState::CHECKED],
        }
    }
}

/// The pointer's part of a query, by index: at rest, hovered, pressed
/// under the pointer, and pressed by a key with the pointer away (Breeze
/// draws the hover line only for `State_MouseOver`; a key's press sets
/// `State_Sunken` alone, all-lanes item 8a).
const POINTER: [WidgetState; 4] = [
    WidgetState::NONE,
    WidgetState::HOVER,
    WidgetState::HOVER.union(WidgetState::PRESSED),
    WidgetState::PRESSED,
];

/// The focus's part of a query, by index: none, focused, focused by a key.
const FOCUSED: [WidgetState; 3] = [
    WidgetState::NONE,
    WidgetState::FOCUSED,
    WidgetState::FOCUSED.union(WidgetState::FOCUS_VISIBLE),
];

/// What a check box or a radio button draws in one state.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StateLook {
    /// The box or the circle.
    pub(crate) indicator: Look,
    /// The check box's mark: its colour and opacity where stated.
    pub(crate) mark: MarkPaint,
    /// The radio button's dot, drawn while selected.
    pub(crate) dot: Option<Look>,
    /// The label's colour, where stated.
    pub(crate) label: Option<Color>,
}

impl StateLook {
    /// This state faded by `opacity` as one control over `backdrop`.
    fn faded_over(&self, backdrop: Color, opacity: f32) -> Self {
        let under = self
            .indicator
            .fill()
            .map_or(backdrop, |fill| composite_over(fill, backdrop));
        Self {
            indicator: self.indicator.clone().faded_over(backdrop, opacity),
            mark: MarkPaint {
                color: self
                    .mark
                    .color
                    .map(|color| faded_as_one(backdrop, under, color, opacity)),
                ..self.mark
            },
            dot: self
                .dot
                .clone()
                .map(|dot| dot.faded_over(backdrop, opacity)),
            label: self
                .label
                .map(|color| faded_as_one(backdrop, backdrop, color, opacity)),
        }
    }
}

/// What a [`Checkbox`] or a [`Radio`] draws, read once from the theme
/// ([`toggle_look`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ToggleLook {
    /// By the check's state (off, on and, for a check box, mixed), by the
    /// pointer's ([`POINTER`]) and by the focus's ([`FOCUSED`]).
    pub(crate) states: Vec<[[StateLook; 3]; 4]>,
    /// Disabled, by the check's state.
    pub(crate) disabled: Vec<StateLook>,
    /// The indicator's side.
    pub(crate) size: f32,
    /// The space between the indicator and the label.
    pub(crate) gap: f32,
    /// The radio button's dot's side.
    pub(crate) dot: f32,
    /// The check box's marks, on and mixed, where the theme states a shape
    /// [`super::mark`] draws.
    pub(crate) marks: [Option<Written>; 2],
    /// The focus ring at `FOCUSED` and at `FOCUS_VISIBLE`.
    pub(crate) rings: (Option<RingLook>, Option<RingLook>),
    /// The rings go round the indicator, whose part states its own focus;
    /// else round the whole control.
    pub(crate) ring_on_indicator: bool,
    /// The disabled opacity where it is below 1, by which a disabled
    /// control is faded as one, and the window's colour it is faded over
    /// where the theme states one.
    pub(crate) fade: Option<(f32, Option<Color>)>,
}

/// The parts and the label of one control at `q`.
fn parts(r: &ResolvedTheme, control: Control, q: WidgetState) -> (PartStyle, TextStyle) {
    match control {
        Control::Checkbox => (r.checkbox.indicator(q), r.checkbox.label(q)),
        Control::Radio => (r.radio.indicator(q), r.radio.label(q)),
    }
}

/// The [`ToggleLook`] of `control` in `r`: in each state the indicator's
/// look ([`Look::of`]; corners where the theme states none iced's
/// own, a check box's iced's `checkbox::primary`'s, a radio button's
/// round), the check box's mark colour and opacity (`checkbox.checkmark`),
/// the radio button's dot (`radio.dot`, round where its corners are
/// unstated) and the label's colour; the indicator's least size, iced's
/// own where unstated, and the dot's, iced's half of the circle where
/// unstated; the label gap; the marks `marks.check` and `marks.mixed` in
/// `checkbox.checkmark(CHECKED)` and `(INDETERMINATE)`; the indicator's
/// focus ring where its part states one, else the global ring round the
/// whole control ([`part_ring_look`]); and the disabled opacity.
///
/// # Errors
///
/// [`crate::Unmapped`] where the theme states a value the painter cannot
/// draw, or a focus ring in a form iced cannot draw.
pub(crate) fn toggle_look(r: &ResolvedTheme, control: Control) -> Mapped<ToggleLook> {
    let (rest, _) = parts(r, control, WidgetState::NONE);
    let [own, _] = rest.min_size;
    let size = match (own, control) {
        (Some(own), _) => own,
        (None, Control::Checkbox) => iced_checkbox_size(),
        (None, Control::Radio) => iced_widget::Radio::<(), Theme, ()>::DEFAULT_SIZE,
    };
    let own_corners = match control {
        Control::Checkbox => {
            let status = iced_widget::checkbox::Status::Active { is_checked: false };
            iced_widget::checkbox::primary(&Theme::Light, status)
                .border
                .radius
                .top_left
        }
        Control::Radio => size / 2.0,
    };
    let [own_dot, _] = r.radio.dot(WidgetState::NONE).min_size;
    let dot = own_dot.unwrap_or(size / 2.0);
    let rounded = |mut part: PartStyle, radius: f32| {
        if !part.stated.contains(PartStated::CORNERS) {
            part.corners = Corners::uniform(radius);
            part.stated |= PartStated::CORNERS;
        }
        part
    };
    let (home, ring_homes) = match control {
        Control::Checkbox => ("checkbox.indicator", RingHomes::CHECKBOX),
        Control::Radio => ("radio.indicator", RingHomes::RADIO),
    };
    let state = |q: WidgetState| -> Mapped<StateLook> {
        let (indicator, label) = parts(r, control, q);
        Ok(StateLook {
            indicator: Look::of(&rounded(indicator, own_corners), home, None)?,
            mark: match control {
                Control::Checkbox => MarkPaint::of(&r.checkbox.checkmark(q)),
                Control::Radio => MarkPaint {
                    color: None,
                    opacity: None,
                },
            },
            dot: match control {
                Control::Checkbox => None,
                Control::Radio => Some(Look::of(
                    &rounded(r.radio.dot(q), dot / 2.0),
                    "radio.dot",
                    None,
                )?),
            },
            label: text_color_of(&label),
        })
    };
    let mut states = Vec::new();
    let mut disabled = Vec::new();
    let [unfocused, focused, by_key] = FOCUSED;
    let [rest, hovered, pressed, key_pressed] = POINTER;
    for &check in control.checks() {
        let row = |pointer: WidgetState| -> Mapped<[StateLook; 3]> {
            Ok([
                state(check | pointer | unfocused)?,
                state(check | pointer | focused)?,
                state(check | pointer | by_key)?,
            ])
        };
        states.push([row(rest)?, row(hovered)?, row(pressed)?, row(key_pressed)?]);
        disabled.push(state(check | WidgetState::DISABLED)?);
    }
    let (focused_part, _) = parts(r, control, WidgetState::FOCUSED);
    let ring_on_indicator = focused_part.stated.contains(PartStated::FOCUS);
    let ring_radius = if ring_on_indicator {
        Look::of(&rounded(focused_part, own_corners), home, None)?.radius()
    } else {
        0.0
    };
    let ring = |flags: WidgetState| {
        let (part, _) = parts(r, control, flags);
        part_ring_look(r, &part, ring_homes, ring_radius)
    };
    let mark = |shape: &Option<native_theme::MarkShape>, q: WidgetState| {
        shape
            .as_ref()
            .and_then(|shape| Written::of(shape, &r.checkbox.checkmark(q), Turn::Down).ok())
    };
    let marks = match control {
        Control::Checkbox => [
            mark(&r.marks.check, WidgetState::CHECKED),
            mark(&r.marks.mixed, WidgetState::INDETERMINATE),
        ],
        Control::Radio => [None, None],
    };
    let (gap, opacity) = match control {
        Control::Checkbox => (r.checkbox.label_gap, r.checkbox.disabled_opacity),
        Control::Radio => (r.radio.label_gap, r.radio.disabled_opacity),
    };
    let fade = opacity
        .filter(|opacity| opacity.is_finite() && *opacity < 1.0)
        .map(|opacity| (opacity, r.colors.window.background.map(to_color)));
    Ok(ToggleLook {
        states,
        disabled,
        size,
        gap,
        dot,
        marks,
        rings: (
            ring(WidgetState::FOCUSED)?,
            ring(WidgetState::FOCUS_VISIBLE)?,
        ),
        ring_on_indicator,
        fade,
    })
}

/// The side of iced's own check box's box: an iced `Checkbox` with no
/// label laid out (its `DEFAULT_SIZE` is private).
fn iced_checkbox_size() -> f32 {
    let mut iced = iced_widget::Checkbox::<(), Theme, ()>::new(false);
    let mut tree = Tree::new(&iced as &dyn Widget<(), Theme, ()>);
    let limits = layout::Limits::new(Size::ZERO, Size::INFINITE);
    iced.layout(&mut tree, &(), &limits).size().width
}

/// `Unmapped` at the window's colour where the look fades a disabled
/// control and the theme states no window to fade it over.
fn fade_needs_window(look: &ToggleLook) -> Mapped<()> {
    if look.fade.is_some_and(|(_, window)| window.is_none()) {
        Err(crate::Unmapped("colors.window.background"))
    } else {
        Ok(())
    }
}

/// A check box of the theme's look, which takes the keyboard focus.
///
/// Its box (`checkbox.indicator`), mark and label are drawn as the theme
/// states them for its state (`CHECKED` on, `INDETERMINATE` mixed) at rest,
/// hovered (also while checked or mixed), pressed, focused and disabled;
/// the box is `checkbox.indicator`'s least size, `checkbox.label_gap` from
/// the label. The mark is `marks.check`, and `marks.mixed` while mixed, in
/// `checkbox.checkmark`'s size, stroke and colour ([`super::mark`]); where
/// the theme states no shape, or one the mark cannot be drawn from, the
/// mark is iced's own check glyph, and a mixed box has none: iced has no
/// mark for it. The focus ring goes round the box where
/// `checkbox.indicator` states a focus, else round the whole control
/// (`focus_ring`).
///
/// A left press anywhere on it gives it the focus and a press elsewhere
/// takes it away; a click toggles it, and so do Space and Select while it
/// holds the focus, once for each press of the key, at its release, as
/// Qt's buttons, the box drawn pressed while the key is held and let go
/// untoggled by Escape or the focus leaving; Enter is left to the
/// application (a dialog's default
/// button): off and mixed ask
/// `true`, on asks `false`. A check box with no message is disabled: no
/// Tab stop, no focus. A disabled box is faded as one over the window
/// where `checkbox.disabled_opacity` is below 1 ([`Checkbox::backdrop`]).
///
/// Requires the `widgets` feature (on by default) and a renderer that draws
/// svgs (iced's `svg` feature).
pub struct Checkbox<'a, Message, Renderer> {
    label: Element<'a, Message, Theme, Renderer>,
    checked: Checked,
    on_toggle: Option<Box<dyn Fn(bool) -> Message + 'a>>,
    backdrop: Option<Color>,
    id: Option<widget::Id>,
    look: Arc<ToggleLook>,
}

impl<'a, Message, Renderer> Checkbox<'a, Message, Renderer> {
    /// A check box of `r` in `checked` showing `label`, disabled until
    /// [`Self::on_toggle_maybe`] gives it a message.
    ///
    /// # Errors
    ///
    /// [`crate::Unmapped`] where the theme states the box, its focus ring or
    /// a value the painter cannot draw, and, where
    /// `checkbox.disabled_opacity` is below 1, at `colors.window.background`
    /// where the theme states no window colour to fade a disabled box over.
    pub fn new(
        r: &ResolvedTheme,
        label: impl Into<Element<'a, Message, Theme, Renderer>>,
        checked: Checked,
    ) -> Mapped<Self> {
        let look = toggle_look(r, Control::Checkbox)?;
        fade_needs_window(&look)?;
        Ok(Self {
            label: label.into(),
            checked,
            on_toggle: None,
            backdrop: None,
            id: None,
            look: Arc::new(look),
        })
    }

    /// The message a toggle sends, from the state it asks for: `true` from
    /// off and from mixed, `false` from on; `None` disables the box.
    #[must_use]
    pub fn on_toggle_maybe(mut self, on_toggle: Option<impl Fn(bool) -> Message + 'a>) -> Self {
        self.on_toggle = on_toggle.map(|f| Box::new(f) as Box<dyn Fn(bool) -> Message + 'a>);
        self
    }

    /// The opaque colour under the box, over which a disabled box is faded
    /// where `checkbox.disabled_opacity` is below 1; the window's,
    /// `colors.window.background`, where unset.
    #[must_use]
    pub fn backdrop(mut self, color: Color) -> Self {
        self.backdrop = Some(color);
        self
    }

    /// The box's id, by which iced's focus operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// A radio button of the theme's look, which takes the keyboard focus.
///
/// Its circle (`radio.indicator`), its dot (`radio.dot`, while selected,
/// as large as its least size, half the circle where unstated, centred)
/// and its label are drawn as the theme states them for its state
/// (`CHECKED` selected) at rest, hovered, pressed, focused and disabled;
/// the circle is `radio.indicator`'s least size, `radio.label_gap` from the
/// label. The focus ring goes round the circle where `radio.indicator`
/// states a focus, else round the whole control.
///
/// A left press anywhere on it gives it the focus and a press elsewhere
/// takes it away; a click sends its message, and so do Space and Select
/// while it holds the focus, once for each press of the key, at its
/// release; Enter is left to the application. A radio
/// button with no message is disabled: drawn in `radio.*(DISABLED)`, no
/// Tab stop, no focus.
///
/// Requires the `widgets` feature (on by default) and a renderer that draws
/// svgs (iced's `svg` feature), as the check box it shares its widget with.
pub struct Radio<'a, Message, Renderer> {
    label: Element<'a, Message, Theme, Renderer>,
    selected: bool,
    on_press: Option<Message>,
    backdrop: Option<Color>,
    id: Option<widget::Id>,
    look: Arc<ToggleLook>,
}

impl<'a, Message, Renderer> Radio<'a, Message, Renderer> {
    /// A radio button of `r`, `selected` or not, showing `label`, disabled
    /// until [`Self::on_press_maybe`] gives it a message.
    ///
    /// # Errors
    ///
    /// As [`Checkbox::new`], at `radio.*`.
    pub fn new(
        r: &ResolvedTheme,
        label: impl Into<Element<'a, Message, Theme, Renderer>>,
        selected: bool,
    ) -> Mapped<Self> {
        let look = toggle_look(r, Control::Radio)?;
        fade_needs_window(&look)?;
        Ok(Self {
            label: label.into(),
            selected,
            on_press: None,
            backdrop: None,
            id: None,
            look: Arc::new(look),
        })
    }

    /// The message a press sends; `None` disables the button.
    #[must_use]
    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.on_press = message;
        self
    }

    /// The opaque colour under the button, over which a disabled button is
    /// faded where `radio.disabled_opacity` is below 1; the window's where
    /// unset.
    #[must_use]
    pub fn backdrop(mut self, color: Color) -> Self {
        self.backdrop = Some(color);
        self
    }

    /// The button's id, by which iced's focus operations find it.
    #[must_use]
    pub fn id(mut self, id: impl Into<widget::Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

/// The widget a [`Checkbox`] or a [`Radio`] becomes.
struct Toggle<'a, Message, Renderer> {
    control: Control,
    label: Element<'a, Message, Theme, Renderer>,
    /// The check's state, an index into the look's states.
    check: usize,
    /// The message a click or a key sends; `None`: disabled.
    message: Option<Message>,
    backdrop: Option<Color>,
    id: Option<widget::Id>,
    look: Arc<ToggleLook>,
}

/// The control's own state: pressed, its focus, and the pointer's index at
/// the last redraw request.
struct State {
    pressed: bool,
    /// Space or Select went down while focused and is not yet released.
    key_held: bool,
    focus: Focus,
    pointer: Option<usize>,
}

/// Whether `named` clicks a focused check box, radio button or switch:
/// Space and Select, Qt's `ButtonPressKeys` (`QPlatformTheme::themeHint`,
/// which plasma-integration does not override), on which
/// `QAbstractButton` acts at the key's release. Enter is not one: it goes
/// on to the dialog's default button.
pub(crate) fn is_click_key(named: keyboard::key::Named) -> bool {
    matches!(
        named,
        keyboard::key::Named::Space | keyboard::key::Named::Select
    )
}

impl<Message, Renderer> Toggle<'_, Message, Renderer> {
    fn enabled(&self) -> bool {
        self.message.is_some()
    }

    /// The pointer's state, an index of [`POINTER`]: pressed while Space or
    /// Select holds the focused control down, hovered too only where the
    /// pointer is over it.
    fn pointer(&self, state: &State, bounds: Rectangle, cursor: mouse::Cursor) -> usize {
        if state.key_held {
            if cursor.is_over(bounds) { 2 } else { 3 }
        } else if !cursor.is_over(bounds) {
            0
        } else if state.pressed {
            2
        } else {
            1
        }
    }

    /// The look of the state to draw.
    fn state_look(&self, state: &State, focus: Focus) -> Option<StateLook> {
        let look = &self.look;
        if !self.enabled() {
            let disabled = look.disabled.get(self.check)?;
            return Some(match look.fade {
                Some((opacity, window)) => match self.backdrop.or(window) {
                    Some(backdrop) => disabled.faded_over(backdrop, opacity),
                    None => disabled.clone(),
                },
                None => disabled.clone(),
            });
        }
        let focused = if !(focus.field && focus.window) {
            0
        } else if focus.by_key {
            2
        } else {
            1
        };
        look.states
            .get(self.check)?
            .get(state.pointer.unwrap_or_default())?
            .get(focused)
            .cloned()
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for Toggle<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: text::Renderer + svg::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            pressed: false,
            key_held: false,
            focus: Focus {
                field: false,
                window: true,
                key_last: false,
                by_key: false,
            },
            pointer: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.label)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.label));
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let Some(child) = tree.children.first_mut() else {
            return layout::Node::new(Size::ZERO);
        };
        let size = self.look.size;
        layout::next_to_each_other(
            limits,
            self.look.gap,
            |_| layout::Node::new(Size::new(size, size)),
            |limits| self.label.as_widget_mut().layout(child, renderer, limits),
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds();
        if self.enabled()
            && let Some(state) = state_mut::<State>(tree)
        {
            operation.focusable(self.id.as_ref(), bounds, &mut state.focus);
        }
        operation.container(self.id.as_ref(), bounds);
        let (Some(child), Some(label)) = (tree.children.first_mut(), layout.children().nth(1))
        else {
            return;
        };
        operation.traverse(&mut |operation| {
            self.label
                .as_widget_mut()
                .operate(child, label, renderer, operation);
        });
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
        let bounds = layout.bounds();
        let enabled = self.enabled();
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        let before = state.focus;
        if let Some(key) = key_or_pointer(event) {
            state.focus.key_last = key;
        }
        match event {
            Event::Window(window::Event::Focused) => state.focus.window = true,
            Event::Window(window::Event::Unfocused) => state.focus.window = false,
            _ => {}
        }
        if !enabled {
            state.focus.unfocus();
            state.pressed = false;
            state.key_held = false;
        }
        if let (Some(child), Some(label)) = (tree.children.first_mut(), layout.children().nth(1)) {
            self.label.as_widget_mut().update(
                child, event, label, cursor, renderer, clipboard, shell, viewport,
            );
        }
        let Some(state) = state_mut::<State>(tree) else {
            return;
        };
        // A press elsewhere takes the focus even where a widget before this
        // one captured it, as iced's text input lets it go: iced's `Column`
        // hands every child each event.
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
        | Event::Touch(touch::Event::FingerPressed { .. }) = event
            && !cursor.is_over(bounds)
        {
            state.focus.unfocus();
        }
        if enabled && !shell.is_event_captured() {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. }) => {
                    if cursor.is_over(bounds) {
                        state.focus.focus();
                        state.pressed = true;
                        shell.capture_event();
                    }
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerLifted { .. }) => {
                    if state.pressed {
                        state.pressed = false;
                        if cursor.is_over(bounds)
                            && let Some(message) = &self.message
                        {
                            shell.publish(message.clone());
                        }
                        shell.capture_event();
                    }
                }
                Event::Touch(touch::Event::FingerLost { .. }) => state.pressed = false,
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(named),
                    repeat,
                    ..
                }) if state.focus.field && is_click_key(*named) => {
                    if !repeat {
                        state.key_held = true;
                    }
                    shell.capture_event();
                }
                Event::Keyboard(keyboard::Event::KeyReleased {
                    key: keyboard::Key::Named(named),
                    ..
                }) if state.key_held && is_click_key(*named) => {
                    state.key_held = false;
                    if state.focus.field
                        && let Some(message) = &self.message
                    {
                        shell.publish(message.clone());
                    }
                    shell.capture_event();
                }
                // Escape while the key holds the control pressed lets it go
                // without toggling it, as `QAbstractButton` does.
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                }) if state.key_held => {
                    state.key_held = false;
                    shell.capture_event();
                }
                _ => {}
            }
        }
        // A control the key holds pressed that loses the focus, or whose
        // window loses it, is let go without being toggled.
        if state.key_held && !(state.focus.field && state.focus.window) {
            state.key_held = false;
        }
        let pointer = self.pointer(state, bounds, cursor);
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            state.pointer = Some(pointer);
        } else if state.pointer.is_some_and(|last| last != pointer) || state.focus != before {
            shell.request_redraw();
        }
    }

    /// The indicator through the part painter; the check box's mark, or
    /// the radio button's dot, centred on it; the label in the state's
    /// colour; the focus ring round the indicator or the whole control.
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
        let Some(state) = state_of::<State>(tree) else {
            return;
        };
        let focus = Focus {
            field: state.focus.field && self.enabled(),
            ..state.focus
        };
        let (Some(look), Some(indicator)) =
            (self.state_look(state, focus), layout.children().next())
        else {
            return;
        };
        let bounds = indicator.bounds();
        draw_indicator(
            renderer,
            bounds,
            (&self.look, self.control, self.check),
            &look,
            style.text_color,
            viewport,
        );
        if let (Some(child), Some(label)) = (tree.children.first(), layout.children().nth(1)) {
            self.label.as_widget().draw(
                child,
                renderer,
                theme,
                &renderer::Style {
                    text_color: look.label.unwrap_or(style.text_color),
                },
                label,
                cursor,
                viewport,
            );
        }
        if let Some(ring) = focus.shown(self.look.rings.0, self.look.rings.1) {
            let around = if self.look.ring_on_indicator {
                bounds
            } else {
                layout.bounds()
            };
            for (quad, background) in [ring.quad(around), ring.inner_quad(around)]
                .into_iter()
                .flatten()
            {
                renderer.fill_quad(quad, background);
            }
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.enabled() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let child = tree.children.first_mut()?;
        let label = layout.children().nth(1)?;
        self.label
            .as_widget_mut()
            .overlay(child, label, renderer, viewport, translation)
    }
}

/// The indicator of `control` in check state `check` (an index of
/// [`Control::checks`]) drawn on `bounds` in the state `look` of the
/// control's `toggle`: the box or the circle, then the check box's mark
/// (iced's own where the theme states no shape for the checked one) in the
/// mark's colour, else `text_color`, or the radio button's dot.
pub(crate) fn draw_indicator<Renderer: text::Renderer + svg::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    (toggle, control, check): (&ToggleLook, Control, usize),
    look: &StateLook,
    text_color: Color,
    viewport: &Rectangle,
) {
    paint_part(renderer, bounds, &look.indicator);
    match (control, check) {
        (Control::Checkbox, 1) => {
            let color = look.mark.color.unwrap_or(text_color);
            match toggle.marks.first().and_then(Option::as_ref) {
                Some(mark) => {
                    mark.draw(
                        renderer,
                        bounds.center(),
                        color,
                        look.mark.opacity,
                        *viewport,
                    );
                }
                None => iced_check(renderer, bounds, color, viewport),
            }
        }
        (Control::Checkbox, 2) => {
            if let Some(mark) = toggle.marks.get(1).and_then(Option::as_ref) {
                let color = look.mark.color.unwrap_or(text_color);
                mark.draw(
                    renderer,
                    bounds.center(),
                    color,
                    look.mark.opacity,
                    *viewport,
                );
            }
        }
        (Control::Radio, 1) => {
            if let Some(dot) = &look.dot {
                let side = toggle.dot;
                let centre = bounds.center();
                let at = Rectangle {
                    x: centre.x - side / 2.0,
                    y: centre.y - side / 2.0,
                    width: side,
                    height: side,
                };
                paint_part(renderer, at, dot);
            }
        }
        _ => {}
    }
}

/// iced's own check mark, as its check box draws it (iced_widget 0.14.2
/// `src/checkbox.rs`, `draw`): the renderer's `CHECKMARK_ICON` of its icon
/// font at 0.7 of the box, centred.
fn iced_check<Renderer: text::Renderer>(
    renderer: &mut Renderer,
    bounds: Rectangle,
    color: Color,
    viewport: &Rectangle,
) {
    renderer.fill_text(
        text::Text {
            content: Renderer::CHECKMARK_ICON.to_string(),
            font: Renderer::ICON_FONT,
            size: Pixels(bounds.height * 0.7),
            line_height: text::LineHeight::default(),
            bounds: bounds.size(),
            align_x: text::Alignment::Center,
            align_y: alignment::Vertical::Center,
            shaping: text::Shaping::Basic,
            wrapping: text::Wrapping::default(),
        },
        bounds.center(),
        color,
        *viewport,
    );
}

impl<'a, Message, Renderer> From<Checkbox<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer + svg::Renderer + 'a,
{
    fn from(checkbox: Checkbox<'a, Message, Renderer>) -> Self {
        let asks = checkbox.checked != Checked::On;
        Element::new(Toggle {
            control: Control::Checkbox,
            label: checkbox.label,
            check: checkbox.checked.index(),
            message: checkbox.on_toggle.map(|f| f(asks)),
            backdrop: checkbox.backdrop,
            id: checkbox.id,
            look: checkbox.look,
        })
    }
}

impl<'a, Message, Renderer> From<Radio<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: text::Renderer + svg::Renderer + 'a,
{
    fn from(radio: Radio<'a, Message, Renderer>) -> Self {
        Element::new(Toggle {
            control: Control::Radio,
            label: radio.label,
            check: usize::from(radio.selected),
            message: radio.on_press,
            backdrop: radio.backdrop,
            id: radio.id,
            look: radio.look,
        })
    }
}

#[cfg(test)]
mod tests;
