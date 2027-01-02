//! The caret a [`TextField`](super::TextField) draws itself, in place of
//! gpui-base's, where the theme states one gpui-base cannot draw: another
//! width (`caret.width`), a blink that fades (`caret.fade_ms`) or whose two
//! times differ (`caret.blink_on_ms`, `caret.blink_off_ms`), or one that
//! answers keys as GTK's do (`CaretTyping::Unaffected`, `RestartsAtKey`).
//! gpui-base draws a caret 1 px wide that goes and comes at once in equal phases and rests
//! at a key, and keeps its blink's phase to itself (gpui-base 1.1.0
//! `src/input/base/blink_cursor.rs`), so the caret here has a clock of its
//! own.

use std::ops::Range;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Bounds, ContentMask, Context, ElementId, Entity, Hsla, IntoElement, Pixels,
    Styled as _, Subscription, Task, WeakEntity, Window, canvas, fill, point, px, size,
};
use gpui_base::input::CursorBlink;
use gpui_component::ActiveTheme as _;
use native_theme::{CaretSpec, CaretTyping, ResolvedTheme};

/// The width of gpui-base's caret, in logical pixels (`CURSOR_WIDTH`,
/// gpui-base 1.1.0 `src/input/base/blink_cursor.rs`), which a caret of an
/// unstated width keeps.
const BASE_WIDTH: f32 = 1.0;

/// When a caret is shown, counted from its last start: for `on`, then hidden
/// for `off`, over and over, until `stop`, from which on it stays shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Blink {
    on: Duration,
    /// Zero for a caret that does not blink.
    off: Duration,
    /// How long it fades out at the end of `on` and in at the end of `off`,
    /// each a time shorter than this as a whole.
    fade: Duration,
    stop: Option<Duration>,
}

impl Blink {
    /// The blink `caret` states; `None` where it states not both its times.
    fn stated(caret: &CaretSpec) -> Option<Self> {
        let ms = |ms: u32| Duration::from_millis(ms.into());
        Some(Self {
            on: ms(caret.blink_on_ms?),
            off: ms(caret.blink_off_ms?),
            fade: caret.fade_ms.map(ms).unwrap_or_default(),
            stop: caret.blink_timeout_ms.map(ms),
        })
    }

    /// gpui-base's `policy`, without its rest after a key press.
    fn of(policy: CursorBlink) -> Self {
        let phase = policy.interval().unwrap_or_default();
        Self {
            on: phase,
            off: phase,
            fade: Duration::ZERO,
            stop: policy.idle_timeout(),
        }
    }

    /// Whether gpui-base's blink, of equal phases that change at once, is
    /// this one.
    fn is_base(&self) -> bool {
        self.off.is_zero() || (self.fade.is_zero() && self.on == self.off)
    }

    /// How long until the caret hides or shows whole, and whether it is in
    /// its shown time; `None` where it does not blink, or in a cycle longer
    /// than `u64` nanoseconds count, 584 years.
    fn phase(&self, since: Duration) -> Option<(Duration, bool)> {
        if self.off.is_zero() {
            return None;
        }
        let cycle = self.on.checked_add(self.off)?;
        let at = since.as_nanos().checked_rem(cycle.as_nanos())?;
        let at = Duration::from_nanos(u64::try_from(at).ok()?);
        Some(if at < self.on {
            (self.on.saturating_sub(at), true)
        } else {
            (cycle.saturating_sub(at), false)
        })
    }

    /// The fade at the end of its shown time, or of its hidden one.
    fn fade_of(&self, shown: bool) -> Duration {
        self.fade.min(if shown { self.on } else { self.off })
    }

    /// Whether the blink has ended, `quiet` after what last kept it going.
    fn ended(&self, quiet: Duration) -> bool {
        self.stop.is_some_and(|stop| quiet >= stop)
    }

    /// How much later the blink has to have started for the caret to be
    /// shown `since` its start, its next turn as far off as it was: the
    /// hidden time in its shown one's place, a shorter shown one from its
    /// beginning; nothing where it is shown already.
    fn shown_by(&self, since: Duration) -> Duration {
        match self.phase(since) {
            Some((left, false)) => {
                let at = self.on.saturating_add(self.off).saturating_sub(left);
                self.off.min(at)
            }
            _ => Duration::ZERO,
        }
    }

    /// The share of its colour the caret is drawn at, `since` its start and
    /// `quiet` after what last kept the blink going.
    fn opacity(&self, since: Duration, quiet: Duration) -> f32 {
        let Some((left, shown)) = self.phase(since).filter(|_| !self.ended(quiet)) else {
            return 1.0;
        };
        let fade = self.fade_of(shown);
        let to_go = if left < fade {
            left.div_duration_f32(fade)
        } else {
            1.0
        };
        if shown { to_go } else { 1.0 - to_go }
    }

    /// How long the caret stays as it is, from then on: zero while it fades,
    /// `None` where it changes no more. A blink that starts in `ahead` has
    /// the caret shown until then, `since` zero.
    fn steady_for(&self, ahead: Duration, since: Duration, quiet: Duration) -> Option<Duration> {
        let (left, shown) = self.phase(since).filter(|_| !self.ended(quiet))?;
        let steady = ahead.saturating_add(left.saturating_sub(self.fade_of(shown)));
        Some(match self.stop {
            Some(stop) => steady.min(stop.saturating_sub(quiet)),
            None => steady,
        })
    }
}

/// The caret a theme states where gpui-base cannot draw it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Look {
    /// Its width, in logical pixels: positive and finite.
    width: f32,
    blink: Blink,
    /// What typing does to the blink (`input.caret_typing`,
    /// `text_area.caret_typing`).
    typing: Option<CaretTyping>,
}

impl Look {
    /// The caret of `r` in a field it states `typing` for; `None` where
    /// gpui-base draws it as stated. The blink is the application's own
    /// where it installed another (`Theme::cursor_blink`) than the one
    /// [`apply`](crate::apply) did, and gpui-base's where the theme states
    /// none.
    pub(super) fn of(r: &ResolvedTheme, typing: Option<CaretTyping>, cx: &App) -> Option<Self> {
        let caret = &r.caret;
        let width = caret.width.filter(|w| w.is_finite() && *w > 0.0);
        let installed = cx.theme().cursor_blink;
        let applied = crate::caret_blink_of(
            caret.blink_on_ms,
            caret.blink_off_ms,
            caret.blink_timeout_ms,
        );
        let blink = match Blink::stated(caret).filter(|_| applied == Some(installed)) {
            Some(stated) => stated,
            None => Blink::of(installed),
        };
        let width = width.unwrap_or(BASE_WIDTH);
        // gpui-base's blink rests at a key; the application's own keeps that.
        let as_gtks = press_leaves(typing)
            && applied.is_none_or(|applied| applied == installed)
            && !blink.off.is_zero();
        (width != BASE_WIDTH || !blink.is_base() || as_gtks).then_some(Self {
            width,
            blink,
            typing,
        })
    }
}

/// Whether a press of the pointer leaves the blink's phase under `typing`,
/// as in GTK's fields (gnome-rows.md GN-86.5).
pub(super) fn press_leaves(typing: Option<CaretTyping>) -> bool {
    matches!(
        typing,
        Some(CaretTyping::Unaffected | CaretTyping::RestartsAtKey)
    )
}

/// What a caret's blink answers to: the focus coming or going starts it
/// anew, and the caret moving or the text changing is answered by
/// [`Clock::changed`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Seen {
    /// Whether the field has the focus in an active window, and is enabled.
    pub(super) focused: bool,
    /// The selected text, empty at the caret.
    pub(super) selected: Range<usize>,
    /// The text's length, in bytes.
    pub(super) length: usize,
    /// How many carets the field has.
    pub(super) carets: usize,
}

/// A caret's bounds and the field's, which cuts it, in the window.
pub(super) type CaretBox = (Bounds<Pixels>, Bounds<Pixels>);

/// The time a field's caret blinks by.
pub(super) struct Clock {
    /// When the blink started, as its phase counts; still to come after a
    /// key that starts it as GTK's does ([`Clock::start_at_key`]), the caret
    /// shown until then.
    since: Instant,
    /// What kept it going last, as its time-out counts.
    kept: Instant,
    look: Look,
    seen: Seen,
    /// The caret's next change and the wait for it.
    next: Option<(Instant, Task<()>)>,
    _keys: Subscription,
}

impl Clock {
    fn new(look: Look, seen: Seen, window: &Window, cx: &mut Context<Self>) -> Self {
        let (clock, of) = (cx.weak_entity(), window.window_handle());
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            if window.window_handle() == of && !event.keystroke.is_modifier_key() {
                let arrows = ["left", "right", "up", "down"];
                if arrows.contains(&event.keystroke.key.as_str()) {
                    focused(&clock, cx, Self::arrow);
                } else {
                    focused(&clock, cx, Self::key);
                }
            }
        });
        let now = cx.background_executor().now();
        Self {
            since: now,
            kept: now,
            look,
            seen,
            next: None,
            _keys: keys,
        }
    }

    /// Starts the blink again, shown.
    fn start(&mut self, cx: &mut Context<Self>) {
        self.since = cx.background_executor().now();
        self.kept = self.since;
        self.next = None;
    }

    /// Shows the caret, the blink keeping its phase: it hides at the next
    /// turn.
    fn show(&mut self, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let later = self
            .look
            .blink
            .shown_by(now.saturating_duration_since(self.since));
        if let Some(since) = self.since.checked_add(later) {
            self.since = since;
        }
        self.kept = now;
        self.next = None;
    }

    /// Does what a key's press does to the blink, each repeat a press too: as
    /// the theme states it, else as gpui-base's own, which starts again.
    fn key(&mut self, cx: &mut Context<Self>) {
        match self.look.typing {
            Some(CaretTyping::ShownAtPress) => self.show(cx),
            Some(CaretTyping::Unaffected) => self.start_ended(cx),
            Some(CaretTyping::RestartsAtKey) => self.start_at_key(cx),
            _ => self.start(cx),
        }
    }

    /// Does what an arrow key's press does to the blink: starts it again
    /// under `Unaffected`, else what any key does.
    fn arrow(&mut self, cx: &mut Context<Self>) {
        match self.look.typing {
            Some(CaretTyping::Unaffected) => self.start_at_key(cx),
            _ => self.key(cx),
        }
    }

    /// Does what the caret moving or the text changing does to the blink:
    /// what a key does; where a press of the pointer leaves the blink
    /// ([`press_leaves`]), no more than the key or the press did, unless the
    /// blink had ended.
    fn changed(&mut self, cx: &mut Context<Self>) {
        if press_leaves(self.look.typing) {
            self.start_ended(cx);
        } else {
            self.key(cx);
        }
    }

    /// Starts the blink again as GTK's does at a key: shown, its next fade a
    /// whole cycle less one fade later (gnome-rows.md GN-86.7).
    fn start_at_key(&mut self, cx: &mut Context<Self>) {
        self.start(cx);
        if let Some(since) = self.since.checked_add(self.look.blink.off) {
            self.since = since;
        }
    }

    /// Whether the blink has ended.
    fn ended(&self, cx: &Context<Self>) -> bool {
        let now = cx.background_executor().now();
        let quiet = now.saturating_duration_since(self.kept);
        self.look.blink.ended(quiet)
    }

    /// Starts a blink that has ended again, as GTK's does at a letter and at
    /// a press then (gnome-rows.md GN-86.6, GN-86.7); leaves one that has not
    /// as it is, its end too.
    fn start_ended(&mut self, cx: &mut Context<Self>) {
        if self.ended(cx) {
            self.start(cx);
        }
    }

    /// Puts the blink's end off to its whole time-out from now, its phase as
    /// it is; one that has ended stays so.
    fn put_off(&mut self, cx: &mut Context<Self>) {
        if !self.ended(cx) {
            self.kept = cx.background_executor().now();
        }
    }

    /// As [`Self::put_off`], but one that has ended starts again.
    fn put_off_or_start(&mut self, cx: &mut Context<Self>) {
        self.start_ended(cx);
        self.put_off(cx);
    }

    /// Has the field drawn anew in `wait`.
    fn wake_in(&mut self, wait: Duration, cx: &mut Context<Self>) {
        let passed = cx.background_executor().timer(wait);
        let task = cx.spawn(async move |clock, cx| {
            passed.await;
            // An error is a field no longer drawn.
            let _ = clock.update(cx, |_, cx| cx.notify());
        });
        let due = cx.background_executor().now().checked_add(wait);
        self.next = due.map(|due| (due, task));
    }
}

/// Starts the blink of `clock` again, shown, where its field has the focus.
pub(super) fn restart(clock: &WeakEntity<Clock>, cx: &mut App) {
    focused(clock, cx, Clock::start);
}

/// A press of the pointer in the field of `clock`, where it leaves the
/// blink's phase ([`press_leaves`]), puts the blink's end off (gnome-rows.md
/// GN-86.6). A blink that has ended starts again where the press moves the
/// caret ([`Clock::changed`]), in a text `area` at the caret's own place too.
pub(super) fn pressed(clock: &WeakEntity<Clock>, area: bool, cx: &mut App) {
    if area {
        focused(clock, cx, Clock::put_off_or_start);
    } else {
        focused(clock, cx, Clock::put_off);
    }
}

/// Does `what` to `clock` where its field has the focus, and has it drawn.
fn focused(clock: &WeakEntity<Clock>, cx: &mut App, what: fn(&mut Clock, &mut Context<Clock>)) {
    // An error is a field no longer drawn.
    let _ = clock.update(cx, |clock, cx| {
        if clock.seen.focused {
            what(clock, cx);
            cx.notify();
        }
    });
}

/// The clock of the caret `look` of the field keyed `id`, which shows `seen`,
/// and the caret in `colour`, to be laid after the field: nothing while it is
/// hidden. `caret_box` gives where gpui-base laid it, read once the field is
/// laid out.
pub(super) fn own(
    look: Look,
    id: &ElementId,
    seen: Seen,
    colour: Hsla,
    caret_box: impl Fn(&App) -> Option<CaretBox> + 'static,
    window: &mut Window,
    cx: &mut App,
) -> (Entity<Clock>, Option<AnyElement>) {
    let clock = window.use_keyed_state((id.clone(), "caret"), cx, |window, cx| {
        Clock::new(look, seen.clone(), window, cx)
    });
    let focused = seen.focused;
    if clock.read(cx).look != look {
        clock.update(cx, |clock, _| clock.look = look);
    }
    if clock.read(cx).seen != seen {
        clock.update(cx, |clock, cx| {
            let refocused = clock.seen.focused != seen.focused;
            clock.seen = seen;
            if refocused {
                clock.start(cx);
            } else {
                clock.changed(cx);
            }
        });
    }
    if !focused {
        return (clock, None);
    }
    let now = cx.background_executor().now();
    let (ahead, since, quiet) = {
        let clock = clock.read(cx);
        let past = |then: Instant| now.saturating_duration_since(then);
        let ahead = clock.since.saturating_duration_since(now);
        (ahead, past(clock.since), past(clock.kept))
    };
    match look.blink.steady_for(ahead, since, quiet) {
        Some(wait) if wait.is_zero() => window.request_animation_frame(),
        Some(wait) => {
            let due = clock.read(cx).next.as_ref().map(|(due, _)| *due);
            if due != now.checked_add(wait) {
                clock.update(cx, |clock, cx| clock.wake_in(wait, cx));
            }
        }
        None => {}
    }
    let colour = colour.opacity(look.blink.opacity(since, quiet));
    let drawn = (colour.a > 0.0).then(|| {
        canvas(
            move |_, _, cx| caret_box(cx),
            move |_, caret_box, window, _| {
                if let Some(caret_box) = caret_box {
                    paint(caret_box, look.width, colour, window);
                }
            },
        )
        .absolute()
        .size_0()
        .into_any_element()
    });
    (clock, drawn)
}

/// Paints the caret gpui-base laid at `caret`, `width` wide on whole device
/// pixels, at least one, inside `field`.
fn paint((caret, field): CaretBox, width: f32, colour: Hsla, window: &mut Window) {
    let scale = window.scale_factor();
    let on_grid = |length: f32| (length * scale).round() / scale;
    let width = on_grid(width).max(1.0 / scale);
    let last = f32::from(field.right()) - width;
    let left = on_grid(f32::from(caret.left()).min(last));
    let bar = Bounds::new(
        point(px(left), caret.top()),
        size(px(width), caret.size.height),
    );
    window.with_content_mask(Some(ContentMask { bounds: field }), |window| {
        window.paint_quad(fill(bar, colour));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    /// The blink's share at each time, in milliseconds since its start.
    fn shares<const N: usize>(blink: Blink, at: [u64; N]) -> [f32; N] {
        at.map(|at| blink.opacity(ms(at), ms(at)))
    }

    /// How long the blink changes nothing, `at` milliseconds after its start.
    fn steady(blink: Blink, at: u64) -> Option<Duration> {
        blink.steady_for(Duration::ZERO, ms(at), ms(at))
    }

    fn near(a: &[f32], b: &[f32]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5)
    }

    /// 600 shown and 600 hidden, 300 at each edge: whole until 300, half at
    /// 450, gone at 600, still gone at 900, half at 1050, whole at 1200 and
    /// again from there. Without the fade it is whole until 600 and gone
    /// until 1200.
    #[test]
    fn a_fade_lies_inside_the_blinks_two_times() {
        let blink = |fade| Blink {
            on: ms(600),
            off: ms(600),
            fade: ms(fade),
            stop: None,
        };
        let at = [0, 300, 375, 450, 600, 900, 975, 1050, 1200, 1650];
        let faded = shares(blink(300), at);
        assert!(
            near(
                &faded,
                &[1.0, 1.0, 0.75, 0.5, 0.0, 0.0, 0.25, 0.5, 1.0, 0.5]
            ),
            "{faded:?}"
        );
        let hard = shares(blink(0), [0, 599, 600, 1199, 1200]);
        assert!(near(&hard, &[1.0, 1.0, 0.0, 0.0, 1.0]), "{hard:?}");
    }

    /// The two times as stated, 650 shown and 350 hidden, not their half
    /// sums; a time shorter than the fade fades as a whole: of 350 hidden
    /// with a fade of 500, all 350 come back evenly.
    #[test]
    fn unequal_times_and_a_time_shorter_than_the_fade() {
        let blink = Blink {
            on: ms(650),
            off: ms(350),
            fade: Duration::ZERO,
            stop: None,
        };
        let hard = shares(blink, [0, 500, 649, 650, 999, 1000]);
        assert!(near(&hard, &[1.0, 1.0, 1.0, 0.0, 0.0, 1.0]), "{hard:?}");
        let faded = shares(
            Blink {
                fade: ms(500),
                ..blink
            },
            [150, 400, 650, 825, 1000],
        );
        assert!(near(&faded, &[1.0, 0.5, 0.0, 0.5, 1.0]), "{faded:?}");
    }

    /// After the time-out the caret is shown and changes no more, in what
    /// would be a hidden time too; a caret without a hidden time never
    /// changes.
    #[test]
    fn a_blink_ends_shown() {
        let blink = Blink {
            on: ms(600),
            off: ms(600),
            fade: ms(300),
            stop: Some(ms(10_000)),
        };
        // The ninth cycle starts at 9,600: 375, 400 and 700 into it.
        let ends = shares(blink, [9_975, 10_000, 10_300]);
        assert!(near(&ends, &[0.75, 1.0, 1.0]), "{ends:?}");
        assert_eq!(steady(blink, 9_950), Some(Duration::ZERO));
        assert_eq!(steady(blink, 10_000), None);
        let unblinking = Blink {
            off: Duration::ZERO,
            ..blink
        };
        assert!(near(&shares(unblinking, [0, 700, 5_000]), &[1.0; 3]));
        assert_eq!(steady(unblinking, 700), None);
    }

    /// A caret shown in its hidden time hides at the turn that would have
    /// shown it: at 700 of 600 and 600 it has 500 left, as at 100. In its
    /// shown time nothing moves. Of a shown time shorter than what is left,
    /// 350 of 650, it is shown from its beginning.
    #[test]
    fn a_caret_shown_at_a_press_keeps_its_turn() {
        let blink = |on, off| Blink {
            on: ms(on),
            off: ms(off),
            fade: Duration::ZERO,
            stop: None,
        };
        let late = |blink: Blink, at| blink.shown_by(ms(at));
        assert_eq!(late(blink(600, 600), 100), ms(0));
        assert_eq!(late(blink(600, 600), 700), ms(600));
        assert_eq!(late(blink(600, 600), 1_900), ms(600));
        assert_eq!(late(blink(650, 350), 700), ms(350));
        assert_eq!(late(blink(350, 650), 400), ms(400));
        assert_eq!(late(blink(600, 0), 700), ms(0));
    }

    /// How long nothing changes: to the fade, to the end of the hidden time
    /// less its fade, and never past the time-out.
    #[test]
    fn a_caret_is_drawn_again_when_it_changes() {
        let blink = Blink {
            on: ms(600),
            off: ms(600),
            fade: ms(200),
            stop: Some(ms(1_300)),
        };
        let waits = [0, 100, 400, 500, 600, 1_000, 1_250].map(|at| steady(blink, at));
        assert_eq!(
            waits,
            [400, 300, 0, 0, 400, 0, 50].map(|wait| Some(ms(wait)))
        );
    }

    /// A blink that starts 600 from now changes nothing for these 600 and
    /// its 300 before the fade (gnome-rows.md GN-86.7: 900), and no longer
    /// than to its end. Without the 600 the field would be drawn at 300.
    #[test]
    fn a_blink_still_to_start_waits_for_it() {
        let blink = Blink {
            on: ms(600),
            off: ms(600),
            fade: ms(300),
            stop: Some(ms(10_000)),
        };
        let wait = |quiet| blink.steady_for(ms(600), Duration::ZERO, ms(quiet));
        assert_eq!(wait(0), Some(ms(900)));
        assert_eq!(wait(9_500), Some(ms(500)));
        assert_eq!(wait(10_000), None);
    }
}
