//! A tab bar's scroll buttons under `tab.layout` `QTabBar` (native-theme
//! `TabLayout::QTabBar`, kde-more.md K815, K1000), and their step and hold
//! under `tab.interaction` `QTabBar` (`TabInteraction::QTabBar`, K1001):
//! [`ButtonsLook`], [`buttons`] and [`overflow_probe`].

use std::time::Duration;

use gpui::{
    AnyElement, App, Entity, EntityId, Hsla, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, MouseUpEvent, ParentElement as _, Pixels, ScrollHandle,
    StatefulInteractiveElement as _, Styled as _, Task, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use gpui_base::Placement;
use native_theme::{
    IconStated, MarkShape, PartStated, ResolvedTheme, TabInteraction, TabLayout, WidgetState,
};

use crate::widgets::Mark;

/// How far the forward button overlaps the back one: 1, the two 16 wide at
/// x 269 and 284 (kde-more.md K815, K1000).
const OVERLAP: f32 = 1.0;

/// The room between the strip's end and the buttons: a press forward stops
/// a tab's trailing end 1 before the buttons (kde-more.md K1001).
const BEFORE_BUTTONS: f32 = 1.0;

/// Where a press back puts the leading edge of the tab before the strip's
/// start under `tab.interaction` `QTabBar`: 8 from the bar's leading edge
/// (kde-more.md K1001).
const QT_BACK_INSET: f32 = 8.0;

/// The wait from a press on a button to its first repeat: the buttons'
/// `autoRepeatDelay`, 300 ms (kde-more.md K1000; K1001 read the first
/// repeat 274 to 300 ms after the press).
const REPEAT_DELAY: Duration = Duration::from_millis(300);

/// The wait between the repeats after the first: the buttons'
/// `autoRepeatInterval`, 100 ms (kde-more.md K1000; K1001 read a step about
/// every 100 ms).
const REPEAT_INTERVAL: Duration = Duration::from_millis(100);

/// The debug selector of the button that scrolls the strip back, towards
/// its first tab.
pub(crate) const SCROLL_BACK_SELECTOR: &str = "native-tab-scroll-back";

/// The debug selector of the button that scrolls the strip forward,
/// towards its last tab.
pub(crate) const SCROLL_FORWARD_SELECTOR: &str = "native-tab-scroll-forward";

/// The two scroll buttons' look, from `tab.scroll_button` and
/// `tab.scroll_arrow`, and how a press on one acts.
#[derive(Clone, Debug)]
pub(crate) struct ButtonsLook {
    /// One button's width: `tab.scroll_button`'s `min_size[0]`.
    width: Pixels,
    /// The button's ground, enabled and at an end of the strip (`DISABLED`),
    /// where `tab.scroll_button` states a fill: else none, and the bar's
    /// ground shows.
    ground: [Option<Hsla>; 2],
    /// The arrow: `marks.arrow`, at `tab.scroll_arrow`'s size and stroke,
    /// where the three are stated; else gpui-component's chevron.
    arrow: Option<(MarkShape, Pixels, Pixels)>,
    /// The arrow's colour at rest, under the pointer, pressed and at an end
    /// of the strip, where `tab.scroll_arrow` states it.
    colours: [Option<Hsla>; 4],
    /// Whether a press steps as `QTabBar`'s and a held one repeats
    /// (`tab.interaction` `QTabBar`).
    qt: bool,
}

impl ButtonsLook {
    /// The buttons of a bar `disabled` or not under `r`, where `tab.layout`
    /// is `QTabBar` and `tab.scroll_button` states its width; else `None`,
    /// and the strip scrolls with no buttons, as gpui's does.
    pub(crate) fn of(r: &ResolvedTheme, disabled: bool) -> Option<Self> {
        if r.tab.layout != Some(TabLayout::QTabBar) {
            return None;
        }
        let base = if disabled {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let part = r.tab.scroll_button(base);
        let width = part
            .stated
            .contains(PartStated::MIN_SIZE)
            .then_some(part.min_size[0])
            .flatten()
            .and_then(crate::widgets::length)
            .filter(|width| f32::from(*width) > 0.0)?;
        let ground = [base, base | WidgetState::DISABLED]
            .map(|at| crate::fill_color(&r.tab.scroll_button(at)));
        let arrow = r.tab.scroll_arrow(base);
        let size = arrow
            .stated
            .contains(IconStated::SIZE)
            .then(|| crate::widgets::length(arrow.size))
            .flatten();
        let stroke = arrow
            .stated
            .contains(IconStated::STROKE_WIDTH)
            .then_some(arrow.stroke_width)
            .flatten()
            .and_then(crate::widgets::length);
        let colour = |at: WidgetState| {
            let icon = r.tab.scroll_arrow(at);
            icon.stated
                .contains(IconStated::COLOR)
                .then(|| crate::icon_color(&icon))
        };
        Some(Self {
            width,
            ground,
            arrow: match (r.marks.arrow.clone(), size, stroke) {
                (Some(shape), Some(size), Some(stroke)) => Some((shape, size, stroke)),
                _ => None,
            },
            colours: [
                colour(base),
                colour(base | WidgetState::HOVER),
                colour(base | WidgetState::PRESSED),
                colour(base | WidgetState::DISABLED),
            ],
            qt: r.tab.interaction == Some(TabInteraction::QTabBar),
        })
    }

    /// The room the buttons take beside the strip: the two, the forward one
    /// over the back one's last column, and the room before them.
    pub(crate) fn room(&self) -> f32 {
        2.0 * f32::from(self.width) - OVERLAP + BEFORE_BUTTONS
    }

    /// Where a press back puts the leading edge of the tab before the
    /// strip's start, from the strip's leading edge: [`QT_BACK_INSET`] under
    /// `QTabBar`; else none, at the edge itself, where gpui's
    /// `ScrollHandle::scroll_to_item` reveals a tab.
    fn back_inset(&self) -> Option<f32> {
        self.qt.then_some(QT_BACK_INSET)
    }
}

/// A strip of tabs as its scroll handle last laid it out.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Strip {
    /// Each tab's leading and trailing edge, in tab order, from the strip's
    /// leading edge with the strip at its start.
    pub(crate) spans: Vec<(f32, f32)>,
    /// How far the strip is scrolled from its start, towards its last tab.
    pub(crate) scrolled: f32,
    /// The strip's width.
    pub(crate) view: f32,
    /// How far the strip scrolls at most.
    pub(crate) end: f32,
}

impl Strip {
    /// The strip `scroll` tracks, of `total` tabs, its first one at its
    /// left, or at its right where `rtl`: there the tabs that do not fit
    /// spill past the strip's right edge and gpui's offset scrolls them in
    /// (`TabBar`), so its start is gpui's farthest offset. `None` before the
    /// strip has been laid out.
    pub(crate) fn read(scroll: &ScrollHandle, total: usize, rtl: bool) -> Option<Self> {
        let strip = scroll.bounds();
        let end = f32::from(scroll.max_offset().x).max(0.0);
        let offset = f32::from(scroll.offset().x);
        let (left, right) = (f32::from(strip.left()), f32::from(strip.right()));
        let spans = (0..total)
            .map(|ix| {
                scroll.bounds_for_item(ix).map(|tab| {
                    let (start, stop) = (f32::from(tab.left()), f32::from(tab.right()));
                    if rtl {
                        (right + end - stop, right + end - start)
                    } else {
                        (start - left, stop - left)
                    }
                })
            })
            .collect::<Option<Vec<_>>>()?;
        if spans.is_empty() {
            return None;
        }
        Some(Self {
            spans,
            scrolled: if rtl { end + offset } else { -offset },
            view: f32::from(strip.size.width),
            end,
        })
    }

    /// How wide the tabs are together, from the first one's leading edge
    /// to the last one's trailing edge.
    pub(crate) fn extent(&self) -> f32 {
        let lead = self
            .spans
            .iter()
            .map(|span| span.0)
            .fold(f32::INFINITY, f32::min);
        let trail = self
            .spans
            .iter()
            .map(|span| span.1)
            .fold(f32::NEG_INFINITY, f32::max);
        trail - lead
    }

    /// Where a press scrolls the strip to, as how far it is then scrolled
    /// from its start (kde-more.md K1001). Forward: the first tab whose
    /// trailing end lies past the strip's end, until that end stands at the
    /// strip's end, which lies [`BEFORE_BUTTONS`] before the buttons; so the
    /// tab hidden in part first, then one tab a press, and the last tab
    /// brings the strip to its end. Back: the last tab whose leading edge
    /// lies before `back_inset` from the strip's leading edge (none: the
    /// edge itself), until it stands there; the first tab brings the strip
    /// to its start. Neither past the strip's ends.
    pub(crate) fn step(&self, forward: bool, back_inset: Option<f32>) -> f32 {
        let last = self.spans.len().saturating_sub(1);
        if forward {
            let next = self
                .spans
                .iter()
                .enumerate()
                .map(|(ix, &(_, trail))| (ix, trail - self.view))
                .find(|&(_, to)| to > self.scrolled);
            match next {
                Some((ix, to)) if ix < last => to.max(0.0).min(self.end),
                _ => self.end,
            }
        } else {
            let previous = self
                .spans
                .iter()
                .enumerate()
                .rev()
                .map(|(ix, &(lead, _))| (ix, back_inset.map_or(lead, |inset| lead - inset)))
                .find(|&(_, to)| to < self.scrolled);
            match previous {
                Some((ix, to)) if ix > 0 => to.max(0.0).min(self.end),
                _ => 0.0,
            }
        }
    }

    /// Whether a press on the forward button (`forward`) or the back one
    /// can scroll the strip: the button at an end of the strip is disabled.
    pub(crate) fn can_scroll(&self, forward: bool) -> bool {
        if forward {
            self.scrolled < self.end
        } else {
            self.scrolled > 0.0
        }
    }
}

/// A press on the forward button (`forward`) or the back one of the strip
/// `scroll` tracks ([`Strip::read`]): the strip scrolled as
/// [`Strip::step`] says; whether it moved.
fn press(
    scroll: &ScrollHandle,
    total: usize,
    rtl: bool,
    forward: bool,
    back_inset: Option<f32>,
) -> bool {
    let Some(strip) = Strip::read(scroll, total, rtl) else {
        return false;
    };
    let to = strip.step(forward, back_inset);
    if !(to < strip.scrolled || to > strip.scrolled) {
        return false;
    }
    let x = if rtl { to - strip.end } else { -to };
    scroll.set_offset(point(px(x), scroll.offset().y));
    true
}

/// The two buttons at the strip's trailing end, the left one from right to
/// left, as high as the bar: the back one, its arrow pointing to the
/// strip's start, and over its last column the forward one, its arrow
/// pointing to the strip's end (kde-more.md K815, K1000; [`Mark`] turns an
/// arrow to one side to the other from right to left). Each has its
/// ground and its arrow's colour from [`ButtonsLook`]; under the pointer and
/// pressed its arrow takes those states' colour and its ground does not
/// change. The button at an end of the strip, and both on a bar that is
/// `inert`, are disabled: their arrow at `DISABLED`'s colour under the
/// pointer too, and a press does nothing.
///
/// A left press on an enabled button scrolls the strip as
/// [`Strip::step`] says. Under `tab.interaction` `QTabBar` the back step
/// puts a tab's leading edge [`QT_BACK_INSET`] in, and a held button steps
/// again [`REPEAT_DELAY`] after the press and every [`REPEAT_INTERVAL`]
/// after that, up to the strip's end, until the button comes up
/// (kde-more.md K1001). Under any other rule a press back puts the tab at
/// the strip's leading edge, as gpui reveals a tab, and a held button does
/// not repeat. `held` keeps the repeat; `view` is drawn again after each
/// step.
pub(crate) fn buttons(
    look: &ButtonsLook,
    scroll: &ScrollHandle,
    total: usize,
    rtl: bool,
    inert: bool,
    held: &Entity<Option<Task<()>>>,
    view: EntityId,
) -> AnyElement {
    let strip = Strip::read(scroll, total, rtl);
    let [rest, hovered, pressed, off] = look.colours;
    let back_inset = look.back_inset();
    let repeats = look.qt;
    let button = |forward: bool| {
        let enabled = !inert
            && strip
                .as_ref()
                .is_some_and(|strip| strip.can_scroll(forward));
        let (ground, colour) = if enabled {
            (look.ground[0], rest)
        } else {
            (look.ground[1], off)
        };
        let arrow = match &look.arrow {
            Some((shape, size, stroke)) => Mark::in_text_colour(shape, *size, *stroke)
                .pointing(if forward {
                    Placement::Right
                } else {
                    Placement::Left
                })
                .into_any_element(),
            None => gpui_component::Icon::new(if forward != rtl {
                gpui_component::IconName::ChevronRight
            } else {
                gpui_component::IconName::ChevronLeft
            })
            .into_any_element(),
        };
        let selector = if forward {
            SCROLL_FORWARD_SELECTOR
        } else {
            SCROLL_BACK_SELECTOR
        };
        let release = {
            let held = held.clone();
            move |_: &MouseUpEvent, _: &mut Window, cx: &mut App| {
                held.update(cx, |held, _| *held = None);
            }
        };
        let on_press = {
            let (scroll, held) = (scroll.clone(), held.clone());
            move |_: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                if !press(&scroll, total, rtl, forward, back_inset) {
                    return;
                }
                cx.notify(view);
                if !repeats {
                    return;
                }
                let repeated = scroll.clone();
                let repeat = window.spawn(cx, async move |cx| {
                    let mut wait = REPEAT_DELAY;
                    loop {
                        cx.background_executor().timer(wait).await;
                        wait = REPEAT_INTERVAL;
                        let moved = cx.update(|_, cx| {
                            let moved = press(&repeated, total, rtl, forward, back_inset);
                            if moved {
                                cx.notify(view);
                            }
                            moved
                        });
                        if !matches!(moved, Ok(true)) {
                            break;
                        }
                    }
                });
                held.update(cx, |held, _| *held = Some(repeat));
            }
        };
        div()
            .id(selector)
            .debug_selector(move || selector.into())
            .absolute()
            .top_0()
            .bottom_0()
            .w(look.width)
            .map(|button| {
                if forward != rtl {
                    button.right_0()
                } else {
                    button.left_0()
                }
            })
            .flex()
            .items_center()
            .justify_center()
            .when_some(ground, |button, ground| button.bg(ground))
            .when_some(colour, |button, colour| button.text_color(colour))
            .when(enabled, |button| {
                button
                    .when_some(hovered, |button, colour| {
                        button.hover(move |style| style.text_color(colour))
                    })
                    .when_some(pressed, |button, colour| {
                        button.active(move |style| style.text_color(colour))
                    })
                    .on_mouse_down(MouseButton::Left, on_press)
                    .on_mouse_up(MouseButton::Left, release.clone())
                    .on_mouse_up_out(MouseButton::Left, release)
            })
            .child(arrow)
    };
    div()
        .flex_none()
        .relative()
        .self_stretch()
        .w(px(2.0 * f32::from(look.width) - OVERLAP))
        .child(button(false))
        .child(button(true))
        .into_any_element()
}

/// The room between the strip and the buttons ([`BEFORE_BUTTONS`]), where
/// the bar's ground shows.
pub(crate) fn before_buttons() -> impl IntoElement {
    div().flex_none().w(px(BEFORE_BUTTONS))
}

/// A layer of no size, laid after the strip `scroll` tracks, that reads
/// after the strip's layout whether its `total` tabs and `padding` (the
/// room laid before them and the same after them, where the strip lays
/// any) overflow it, counting the room the buttons take where they stand
/// (`room`), so that the buttons come once the tabs do not fit the bar and
/// go once they do; where the answer is not the one `overflowed` holds, it
/// stores it and asks for the next frame, which lays the bar again.
pub(crate) fn overflow_probe(
    scroll: ScrollHandle,
    total: usize,
    rtl: bool,
    padding: Option<f32>,
    room: Option<f32>,
    overflowed: Entity<bool>,
) -> impl IntoElement {
    canvas(
        move |_, window, cx| {
            let over = Strip::read(&scroll, total, rtl).is_some_and(|strip| {
                let bar = match room {
                    Some(room) => strip.view + room,
                    None => strip.view,
                };
                let tabs = match padding {
                    Some(side) => strip.extent() + 2.0 * side,
                    None => strip.extent(),
                };
                tabs > bar
            });
            if *overflowed.read(cx) != over {
                overflowed.update(cx, |stored, _| *stored = over);
                window.request_animation_frame();
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size(px(0.))
}
