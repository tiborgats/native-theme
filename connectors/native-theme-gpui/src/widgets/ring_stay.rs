//! A focus ring, or a focus line, that goes a stated time after the last key
//! press and comes back with the next one (native-theme
//! `FocusIndicator::timeout_ms`).

use std::time::Duration;

use gpui::{
    AnyElement, App, Context, Div, ElementId, IntoElement, ParentElement as _, RenderOnce,
    Styled as _, Subscription, Task, Window, div,
};
use native_theme::FocusIndicator;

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
}

/// The `bands` of one ring as the children of the element it lies round:
/// themselves where it stays, else inside a box over the element that holds
/// them while the ring is shown.
pub(super) fn staying(stay: Option<Stay>, bands: impl IntoIterator<Item = Div>) -> Vec<AnyElement> {
    let bands: Vec<_> = bands
        .into_iter()
        .map(IntoElement::into_any_element)
        .collect();
    match stay {
        Some(stay) if !bands.is_empty() => vec![Staying { stay, bands }.into_any_element()],
        _ => bands,
    }
}

/// The focus line `line`, laid over the whole of its widget, as
/// [`staying`]'s bands.
pub(super) fn staying_line(stay: Option<Stay>, line: impl IntoElement) -> AnyElement {
    let line = line.into_any_element();
    match stay {
        Some(stay) => Staying {
            stay,
            bands: vec![line],
        }
        .into_any_element(),
        None => line,
    }
}

/// A ring's bands, or a line, shown until its time has passed since the last
/// key press.
struct Staying {
    stay: Stay,
    bands: Vec<AnyElement>,
}

into_element!(Staying);

impl RenderOnce for Staying {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { stay, bands } = self;
        let key = ElementId::NamedInteger("native-focus-ring-stay".into(), stay.after.into());
        let last = window.use_keyed_state(key, cx, |window, cx| LastKey::new(stay, window, cx));
        if let Some(by_key) = stay.by_key
            && last.read(cx).by_key != by_key
        {
            last.update(cx, |last, cx| last.focused(by_key, cx));
        }
        let gone = last.read(cx).gone;
        div()
            .absolute()
            .top_0()
            .right_0()
            .bottom_0()
            .left_0()
            .children(bands.into_iter().filter(|_| !gone))
    }
}

/// Whether a ring's time has passed since the last key press in its window.
struct LastKey {
    after: Duration,
    by_key: bool,
    gone: bool,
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
            after: Duration::from_millis(stay.after.into()),
            by_key,
            gone: false,
            _wait: None,
            _keys: keys,
        };
        last.focused(by_key, cx);
        last
    }

    /// The focus came anew, by a key press or not.
    fn focused(&mut self, by_key: bool, cx: &mut Context<Self>) {
        self.by_key = by_key;
        self.gone = false;
        self._wait = by_key.then(|| self.wait(cx));
    }

    /// A key was pressed: the ring is shown, and its time begins again.
    fn pressed(&mut self, cx: &mut Context<Self>) {
        self._wait = Some(self.wait(cx));
        if std::mem::take(&mut self.gone) {
            cx.notify();
        }
    }

    fn wait(&self, cx: &mut Context<Self>) -> Task<()> {
        let passed = cx.background_executor().timer(self.after);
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
