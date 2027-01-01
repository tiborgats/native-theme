//! A focus ring, or a focus line, that goes a stated time after the last key
//! press and comes back with the next one (native-theme
//! `FocusIndicator::timeout_ms`).

use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Context, Div, ElementId, Global, IntoElement, ParentElement as _, RenderOnce,
    Styled as _, Subscription, Task, Window, WindowId, div, prelude::FluentBuilder as _,
};
use native_theme::FocusIndicator;

use super::FocusRing;
use super::frame::{Fade, Motion};

/// When a key was pressed last in each open window, and how many were, a
/// modifier alone being none, heard from the first [`apply`](crate::apply)
/// on: a ring first drawn later, as the program moves the focus, counts from
/// it too.
struct Presses {
    last: HashMap<WindowId, (Instant, u64)>,
    /// How many there were as the wheel turned last ([`wheel_turned`]).
    turned: HashMap<WindowId, u64>,
    _heard: [Subscription; 2],
}

impl Global for Presses {}

/// Hears the key presses of every window from now on ([`Presses`]), once.
pub(crate) fn hear_presses(cx: &mut App) {
    if cx.has_global::<Presses>() {
        return;
    }
    let keys = cx.intercept_keystrokes(|event, window, cx| {
        if !event.keystroke.is_modifier_key() && cx.has_global::<Presses>() {
            let now = cx.background_executor().now();
            let window = window.window_handle().window_id();
            let last = cx.global_mut::<Presses>().last.entry(window);
            let (at, count) = last.or_insert((now, 0));
            *at = now;
            *count = count.wrapping_add(1);
        }
    });
    let closed = cx.on_window_closed(|cx, window| {
        if cx.has_global::<Presses>() {
            let presses = cx.global_mut::<Presses>();
            presses.last.remove(&window);
            presses.turned.remove(&window);
        }
    });
    cx.set_global(Presses {
        last: HashMap::new(),
        turned: HashMap::new(),
        _heard: [keys, closed],
    });
}

/// How many key presses were heard in `window` so far ([`Presses`]); `None`
/// before the first.
pub(super) fn key_presses(window: &Window, cx: &App) -> Option<u64> {
    let id = window.window_handle().window_id();
    let (_, count) = cx.try_global::<Presses>()?.last.get(&id)?;
    Some(*count)
}

/// Notes that the wheel turned in `window`: no key pressed so far is the last
/// input any more ([`key_since_turn`]).
pub(super) fn wheel_turned(window: &Window, cx: &mut App) {
    if let Some(count) = key_presses(window, cx) {
        let id = window.window_handle().window_id();
        cx.global_mut::<Presses>().turned.insert(id, count);
    }
}

/// Whether a key was pressed in `window` since the wheel turned there last.
pub(super) fn key_since_turn(window: &Window, cx: &App) -> bool {
    let id = window.window_handle().window_id();
    let count = key_presses(window, cx);
    count.is_some()
        && cx
            .try_global::<Presses>()
            .is_some_and(|presses| presses.turned.get(&id).copied() != count)
}

/// How long a ring or a line stays, where its theme states a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Stay {
    /// The time after the last key press, `timeout_ms`, in milliseconds.
    after: u32,
    /// Whether the focus it shows followed a key press: one that followed
    /// none, a click's, has had no key, so it stays until one is pressed.
    /// `None` where the focus has left and its line is fading out, shown or
    /// gone as it was.
    by_key: Option<bool>,
}

impl Stay {
    /// The time the indicator `f` states, for a focus that followed a key
    /// press or not, or has left (`None`); `None` where it states none, and
    /// the indicator stays.
    pub(super) fn of(f: &FocusIndicator, by_key: Option<bool>) -> Option<Self> {
        f.timeout_ms.map(|after| Self { after, by_key })
    }

    /// The same time of a focus that has left.
    pub(super) fn left(self) -> Self {
        Self {
            by_key: None,
            ..self
        }
    }
}

/// The bands `bands` gives `ring` as the children of the element it lies
/// round: themselves where it stays, else inside a box over the element that
/// holds them while the ring is shown, which comes back and goes over the
/// ring's motion, by its opacity and its edges' way in.
pub(super) fn staying<I: IntoIterator<Item = Div>>(
    ring: FocusRing,
    bands: impl FnOnce(FocusRing) -> I + 'static,
) -> Vec<AnyElement> {
    let bands = move |share| {
        bands(ring.moved(share))
            .into_iter()
            .map(IntoElement::into_any_element)
            .collect::<Vec<_>>()
    };
    match ring.stay {
        Some(stay) => vec![
            Staying {
                stay,
                motion: ring.motion,
                bands: Box::new(bands),
            }
            .into_any_element(),
        ],
        None => bands(1.0),
    }
}

/// The focus line `line`, laid over the whole of its widget, as
/// [`staying`]'s bands.
pub(super) fn staying_line(stay: Option<Stay>, line: impl IntoElement) -> AnyElement {
    let line = line.into_any_element();
    match stay {
        Some(stay) => Staying {
            stay,
            motion: [None; 2],
            bands: Box::new(move |_| vec![line]),
        }
        .into_any_element(),
        None => line,
    }
}

/// A ring's bands, or a line, shown until its time has passed since the last
/// key press.
struct Staying {
    stay: Stay,
    /// How they come back and how they go; `None`: at once.
    motion: [Option<Motion>; 2],
    /// Them at a share of their way in.
    bands: Box<dyn FnOnce(f32) -> Vec<AnyElement>>,
}

into_element!(Staying);

impl RenderOnce for Staying {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            stay,
            motion,
            bands,
        } = self;
        let key = ElementId::NamedInteger("native-focus-ring-stay".into(), stay.after.into());
        let last = window.use_keyed_state(key, cx, |window, cx| LastKey::new(stay, window, cx));
        if let Some(by_key) = stay.by_key
            && last.read(cx).by_key != by_key
        {
            last.update(cx, |last, cx| last.focused(by_key, cx));
        }
        let gone = last.update(cx, |last, _| {
            if stay.by_key.is_some() {
                last.drawn_gone = last.gone;
            }
            last.drawn_gone
        });
        let [comes, goes] = motion;
        let share = match comes.or(goes) {
            Some(_) => {
                // A ring whose time had passed before it was drawn has not
                // come yet.
                let fade = window.use_keyed_state("native-focus-ring-fade", cx, |_, _| {
                    if gone { Fade::default() } else { Fade::whole() }
                });
                let motion = if gone { goes } else { comes };
                fade.update(cx, |fade, cx| fade.sample(gone, motion, window, cx))
            }
            None => (!gone).then_some(1.0),
        };
        div()
            .absolute()
            .top_0()
            .right_0()
            .bottom_0()
            .left_0()
            .when_some(share, |over, share| {
                over.opacity(share.clamp(0.0, 1.0)).children(bands(share))
            })
    }
}

/// Whether a ring's time has passed since the last key press in its window.
struct LastKey {
    window: WindowId,
    after: Duration,
    by_key: bool,
    gone: bool,
    /// Whether it was gone as it was last drawn for a control in focus: the
    /// key that takes the focus away is a key press too, and brings back no
    /// ring of the control it left.
    drawn_gone: bool,
    /// The wait for the ring's end, begun anew at each key press.
    _wait: Option<Task<()>>,
    _keys: Subscription,
}

impl LastKey {
    fn new(stay: Stay, window: &Window, cx: &mut Context<Self>) -> Self {
        let (ring, of) = (cx.weak_entity(), window.window_handle());
        // A modifier's key alone is none: gpui sends its keystroke as it is let go.
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() == of && !event.keystroke.is_modifier_key() {
                // An error is a ring no longer drawn.
                let _ = ring.update(cx, Self::pressed);
            }
        });
        let by_key = stay.by_key == Some(true);
        let mut last = Self {
            window: of.window_id(),
            after: Duration::from_millis(stay.after.into()),
            by_key,
            gone: false,
            drawn_gone: false,
            _wait: None,
            _keys: keys,
        };
        last.focused(by_key, cx);
        last
    }

    /// The focus came anew, by a key press or not: by one, the ring's time
    /// counts from the last press in the window, and may have passed already;
    /// where none was heard, from now.
    fn focused(&mut self, by_key: bool, cx: &mut Context<Self>) {
        self.by_key = by_key;
        let now = cx.background_executor().now();
        let pressed = cx
            .try_global::<Presses>()
            .and_then(|presses| presses.last.get(&self.window))
            .map_or(now, |(at, _)| *at);
        let left = self
            .after
            .saturating_sub(now.saturating_duration_since(pressed));
        self.gone = by_key && left.is_zero();
        self._wait = (by_key && !self.gone).then(|| Self::wait(left, cx));
    }

    /// A key was pressed: the ring is shown, and its time begins again.
    fn pressed(&mut self, cx: &mut Context<Self>) {
        self._wait = Some(Self::wait(self.after, cx));
        if std::mem::take(&mut self.gone) {
            cx.notify();
        }
    }

    /// The ring's end in `left`.
    fn wait(left: Duration, cx: &mut Context<Self>) -> Task<()> {
        let passed = cx.background_executor().timer(left);
        cx.spawn(async move |ring, cx| {
            passed.await;
            // An error is a ring no longer drawn.
            let _ = ring.update(cx, |ring, cx| {
                ring.gone = true;
                cx.notify();
            });
        })
    }
}
