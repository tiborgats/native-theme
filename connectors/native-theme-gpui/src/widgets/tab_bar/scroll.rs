//! A tab bar's scroll buttons under `tab.layout` `QTabBar` (native-theme
//! `TabLayout::QTabBar`, kde-more.md K815, K1000), and their step and hold
//! under `tab.interaction` `QTabBar` (`TabInteraction::QTabBar`, K1001):
//! [`ButtonsLook`], [`buttons`] and [`overflow_probe`]; under `tab.layout`
//! `GtkNotebook` (`TabLayout::GtkNotebook`, gnome-black-box.md GN-77) one
//! at each end of a strip of whole tabs: [`Paging`], [`paging_probe`] and
//! [`end_buttons`].

use std::time::Duration;

use gpui::{
    AnyElement, App, Entity, EntityId, Hsla, InteractiveElement as _, IntoElement, MouseButton,
    MouseDownEvent, MouseUpEvent, ParentElement as _, Pixels, ScrollHandle,
    StatefulInteractiveElement as _, Styled as _, Task, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use gpui_base::Placement;
use native_theme::{IconStated, MarkShape, ResolvedTheme, TabInteraction, TabLayout, WidgetState};

use crate::widgets::Mark;

/// How far the forward button overlaps the back one: 1, the two 16 wide at
/// x 269 and 284 (kde-more.md K815, K1000).
const OVERLAP: f32 = 1.0;

/// How far the first and the last tab shown run under the scroll buttons
/// at the strip's ends under `tab.layout` `GtkNotebook`: 1
/// (gnome-black-box.md GN-77, native-theme `TabLayout::GtkNotebook`).
const UNDER_BUTTON: f32 = 1.0;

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

/// The debug selector of gpui-component's chevron in a scroll button, where
/// no mark is drawn ([`ButtonsLook`]).
pub(crate) const SCROLL_ARROW_SELECTOR: &str = "native-tab-scroll-arrow";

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
    /// An enabled button's ground under the pointer and pressed, where
    /// `tab.scroll_button` states a fill for `HOVER` and `PRESSED`
    /// (adwaita's, GN-77).
    lit: [Option<Hsla>; 2],
    /// The arrow: `marks.arrow`, at `tab.scroll_arrow`'s size and stroke,
    /// where the three are stated; else gpui-component's chevron.
    arrow: Option<(MarkShape, Pixels, Pixels)>,
    /// `tab.scroll_arrow`'s size where stated: gpui-component's chevron is
    /// laid at it where no mark is drawn (adwaita's 16, GN-77).
    size: Option<Pixels>,
    /// The arrow's colour at rest, under the pointer, pressed and at an end
    /// of the strip, where `tab.scroll_arrow` states it.
    colours: [Option<Hsla>; 4],
    /// Whether a press steps as `QTabBar`'s and a held one repeats
    /// (`tab.interaction` `QTabBar`).
    qt: bool,
    /// Whether one button stands at each end of the strip, as GTK's
    /// notebook's do (`tab.layout` `GtkNotebook`, GN-77), not the two at
    /// its trailing end, as `QTabBar`'s do.
    ends: bool,
}

impl ButtonsLook {
    /// The buttons of a bar `disabled` or not under `r`, where `tab.layout`
    /// is `QTabBar` or `GtkNotebook` and `tab.scroll_button` states its
    /// width; else `None`, and the strip scrolls with no buttons, as gpui's
    /// does.
    pub(crate) fn of(r: &ResolvedTheme, disabled: bool) -> Option<Self> {
        let ends = match r.tab.layout {
            Some(TabLayout::QTabBar) => false,
            Some(TabLayout::GtkNotebook) => true,
            _ => return None,
        };
        let base = if disabled {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let part = r.tab.scroll_button(base);
        let width = part.min_size[0]
            .and_then(crate::widgets::length)
            .filter(|width| f32::from(*width) > 0.0)?;
        let ground = [base, base | WidgetState::DISABLED]
            .map(|at| crate::fill_color(&r.tab.scroll_button(at)));
        let lit = [base | WidgetState::HOVER, base | WidgetState::PRESSED]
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
            lit,
            arrow: match (r.marks.arrow.clone(), size, stroke) {
                (Some(shape), Some(size), Some(stroke)) => Some((shape, size, stroke)),
                _ => None,
            },
            size,
            colours: [
                colour(base),
                colour(base | WidgetState::HOVER),
                colour(base | WidgetState::PRESSED),
                colour(base | WidgetState::DISABLED),
            ],
            qt: r.tab.interaction == Some(TabInteraction::QTabBar),
            ends,
        })
    }

    /// Whether one button stands at each end of the strip (`tab.layout`
    /// `GtkNotebook`): [`end_buttons`], not [`buttons`].
    pub(crate) fn at_both_ends(&self) -> bool {
        self.ends
    }

    /// Where the strip's tabs start and end inside the buttons at its ends,
    /// from the bar's edges: a button's width less [`UNDER_BUTTON`], the
    /// first and the last tab shown running that far under the buttons.
    pub(crate) fn under(&self) -> f32 {
        (f32::from(self.width) - UNDER_BUTTON).max(0.0)
    }

    /// The room the strip gains where the buttons at its ends go and the
    /// bar's padding `sides` (its two sides together) is laid in their
    /// place.
    pub(crate) fn freed(&self, sides: f32) -> f32 {
        2.0 * self.under() - sides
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
    if !matches!(
        to.partial_cmp(&strip.scrolled),
        Some(std::cmp::Ordering::Less | std::cmp::Ordering::Greater)
    ) {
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
/// pressed its arrow takes those states' colour, and its ground those
/// states' fill where `tab.scroll_button` states one ([`button_box`]). The
/// button at an end of the strip, and both on a bar that is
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
    let back_inset = look.back_inset();
    let repeats = look.qt;
    let button = |forward: bool| {
        let enabled = !inert
            && strip
                .as_ref()
                .is_some_and(|strip| strip.can_scroll(forward));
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
        button_box(look, forward, rtl, enabled).when(enabled, |button| {
            button.on_mouse_down(MouseButton::Left, on_press)
        })
    };
    // A left release anywhere ends a held press, heard before any element
    // can take the release for itself.
    let release = {
        let held = held.clone();
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                window.on_mouse_event(move |event: &MouseUpEvent, phase, _, cx| {
                    if phase == gpui::DispatchPhase::Capture && event.button == MouseButton::Left {
                        held.update(cx, |held, _| *held = None);
                    }
                });
            },
        )
        .absolute()
        .size(px(0.))
    };
    div()
        .flex_none()
        .relative()
        .self_stretch()
        .w(px(2.0 * f32::from(look.width) - OVERLAP))
        .child(button(false))
        .child(button(true))
        .child(release)
        .into_any_element()
}

/// One scroll button's box, the back one or the `forward` one, `enabled`
/// or not, with no press: as high as what holds it, `look`'s width, at the
/// right of it where it is the forward one left to right or the back one
/// right to left, else at its left; its ground and its arrow's colour from
/// `look`, enabled or at an end of the strip, and enabled, under the
/// pointer and pressed, those states' arrow colour and ground where stated.
/// The arrow points to the button's own end: [`Mark`] turns an arrow to
/// one side to the other from right to left, and gpui-component's chevron
/// is chosen so.
fn button_box(
    look: &ButtonsLook,
    forward: bool,
    rtl: bool,
    enabled: bool,
) -> gpui::Stateful<gpui::Div> {
    let [rest, hovered, pressed, off] = look.colours;
    let [hover_ground, press_ground] = look.lit;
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
        None => div()
            .flex_none()
            .debug_selector(|| SCROLL_ARROW_SELECTOR.into())
            .child(
                gpui_component::Icon::new(if forward != rtl {
                    gpui_component::IconName::ChevronRight
                } else {
                    gpui_component::IconName::ChevronLeft
                })
                .when_some(look.size, |icon, size| icon.size(size)),
            )
            .into_any_element(),
    };
    let selector = if forward {
        SCROLL_FORWARD_SELECTOR
    } else {
        SCROLL_BACK_SELECTOR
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
                .hover(move |style| {
                    let style = match hovered {
                        Some(colour) => style.text_color(colour),
                        None => style,
                    };
                    match hover_ground {
                        Some(ground) => style.bg(ground),
                        None => style,
                    }
                })
                .active(move |style| {
                    let style = match pressed {
                        Some(colour) => style.text_color(colour),
                        None => style,
                    };
                    match press_ground {
                        Some(ground) => style.bg(ground),
                        None => style,
                    }
                })
        })
        .child(arrow)
}

/// How a tab is brought into view: in a strip that scrolls sideways, by
/// gpui's `ScrollHandle::scroll_to_item`, just into view; in a strip of
/// whole tabs in rows under `tab.layout` `GtkNotebook` ([`Paging`]), by
/// bringing the tab's row to the top, the row alone in view, so the strip
/// moves by whole tabs and only where the tab was hidden.
#[derive(Clone)]
pub(crate) enum Reveal {
    /// The strip's sideways scroll.
    Strip(ScrollHandle),
    /// The handle a strip of whole tabs lays its rows under.
    Rows(ScrollHandle),
}

impl Reveal {
    /// Bring the tab at `ix` into view at the strip's next layout.
    pub(crate) fn to(&self, ix: usize) {
        match self {
            Self::Strip(scroll) => scroll.scroll_to_item(ix),
            Self::Rows(rows) => rows.scroll_to_top_of_item(ix),
        }
    }
}

/// Where a strip of whole tabs stands under `tab.layout` `GtkNotebook`
/// ([`paging_probe`], [`end_buttons`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Paging {
    /// Whether the tabs overflowed the bar, so the strip shows whole tabs
    /// between a scroll button at each end.
    pub(crate) shown: bool,
    /// Whether a tab lies past the last one shown, so the forward button
    /// can scroll.
    pub(crate) more: bool,
    /// Whether a tab lies before the first one shown (a later row was
    /// brought into view, [`Reveal`]), so the back button can scroll.
    pub(crate) back: bool,
    /// The height of the strip's one row of tabs while the buttons are
    /// shown: the tallest tab shown, read after the strip's layout.
    pub(crate) line: Option<f32>,
}

/// How far below the strip's bottom a tab's top may lie by a float's slack
/// and still count as on the strip's row.
const ROW_SLACK: f32 = 1.0e-3;

/// A layer of no size, laid after the strip whose layout `laid` tracks,
/// which reads after it where the strip of `total` tabs stands under
/// `tab.layout` `GtkNotebook` and stores it in `paging`, asking for the
/// next frame where it changed. With no buttons shown, the buttons come
/// where the tabs overflow the strip ([`Strip::read`]), the row as high as
/// the strip was. With them, the strip lays its tabs in rows of whole tabs,
/// one row alone in view ([`Paging::line`] high), the first or the one a
/// reveal brought there ([`Reveal`]), each row's tabs widened to share it:
/// a tab whose top lies at the strip's bottom or past it is in a later row,
/// and [`Paging::more`] says whether there is one, a tab whose top lies
/// above the strip's top in an earlier row ([`Paging::back`]); the buttons
/// go where neither is and the room `freed` (the buttons' less
/// the bar's padding laid in their place, [`ButtonsLook::freed`]) is not
/// negative, so the tabs then fit at their own widths.
pub(crate) fn paging_probe(
    laid: ScrollHandle,
    total: usize,
    rtl: bool,
    freed: f32,
    paging: Entity<Paging>,
) -> impl IntoElement {
    canvas(
        move |_, window, cx| {
            let now = *paging.read(cx);
            let next = if now.shown {
                paged(&laid, total, now, freed)
            } else {
                unpaged(&laid, total, rtl, now)
            };
            if next != now {
                paging.update(cx, |stored, _| *stored = next);
                window.request_animation_frame();
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .size(px(0.))
}

/// [`paging_probe`] with no buttons shown: shown where the tabs overflow
/// the strip, the row as high as the strip is.
fn unpaged(laid: &ScrollHandle, total: usize, rtl: bool, now: Paging) -> Paging {
    match Strip::read(laid, total, rtl) {
        Some(strip) if strip.extent() > strip.view => Paging {
            shown: true,
            more: true,
            back: false,
            line: Some(f32::from(laid.bounds().size.height)).filter(|line| *line > 0.0),
        },
        _ => now,
    }
}

/// [`paging_probe`] with the buttons shown.
fn paged(laid: &ScrollHandle, total: usize, now: Paging, freed: f32) -> Paging {
    let (top, bottom) = (
        f32::from(laid.bounds().top()),
        f32::from(laid.bounds().bottom()),
    );
    // The handle keeps each tab's bounds as laid out, before its offset,
    // which a reveal moved ([`Reveal::Rows`]).
    let moved = f32::from(laid.offset().y);
    let tabs: Vec<(f32, f32)> = (0..total)
        .filter_map(|ix| laid.bounds_for_item(ix))
        .map(|tab| (f32::from(tab.top()) + moved, f32::from(tab.size.height)))
        .collect();
    if tabs.is_empty() {
        return now;
    }
    let more = tabs.iter().any(|&(at, _)| at >= bottom - ROW_SLACK);
    let back = tabs.iter().any(|&(at, _)| at < top - ROW_SLACK);
    if !more && !back && freed >= 0.0 {
        return Paging::default();
    }
    let line = tabs
        .iter()
        .filter(|&&(at, _)| at >= top - ROW_SLACK && at < bottom - ROW_SLACK)
        .map(|&(_, height)| height)
        .fold(0.0_f32, f32::max);
    Paging {
        shown: true,
        more,
        back,
        line: if line > 0.0 { Some(line) } else { now.line },
    }
}

/// The two buttons at the ends of a strip of whole tabs under
/// `tab.layout` `GtkNotebook`, each as high as the bar and `look`'s width,
/// over the first and the last tab shown by [`UNDER_BUTTON`]: the back one
/// at the strip's leading end, the forward one at its trailing end, each
/// arrow pointing to its own end in both directions (gnome-black-box.md
/// GN-77; [`button_box`]). The one whose end the strip has reached is
/// disabled, its arrow at `DISABLED`'s colour: the back one where no tab
/// lies before the first one shown (`now.back`: the strip stands at its
/// start), the forward one where no tab lies past the last one shown
/// (`now.more`); both on a bar that is `inert`.
///
/// A press does nothing yet: what a press on an arrow does under GTK's
/// notebook (a step of the strip, a page, a repeat while held) is not
/// measured; GNOME probe GN-81 measures it. Until then only a tab brought
/// into view ([`Reveal`]) moves the strip.
pub(crate) fn end_buttons(
    look: &ButtonsLook,
    now: Paging,
    rtl: bool,
    inert: bool,
) -> [AnyElement; 2] {
    let button = |forward: bool| {
        let enabled = !inert && if forward { now.more } else { now.back };
        button_box(look, forward, rtl, enabled)
            .occlude()
            .into_any_element()
    };
    [button(false), button(true)]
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
