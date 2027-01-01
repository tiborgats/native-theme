//! A tab bar's scroll buttons under `tab.layout` `QTabBar` (native-theme
//! `TabLayout::QTabBar`, kde-more.md K815, K1000), and their step and hold
//! under `tab.interaction` `QTabBar` (`TabInteraction::QTabBar`, K1001):
//! [`ButtonsLook`], [`buttons`] and [`overflow_probe`]; under `tab.layout`
//! `GtkNotebook` (`TabLayout::GtkNotebook`, gnome-black-box.md GN-77) one
//! at each end of a strip of whole tabs: [`Paging`], [`paging_probe`] and
//! [`end_buttons`], their press under `tab.interaction` `GtkNotebook`
//! (`TabInteraction::GtkNotebook`, GN-81): [`Press`].

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    AnyElement, App, Entity, EntityId, FocusHandle, Hsla, InteractiveElement as _, IntoElement,
    MouseButton, MouseDownEvent, MouseUpEvent, ParentElement as _, Pixels, RenderOnce,
    ScrollHandle, StatefulInteractiveElement as _, Styled as _, Task, Window, canvas, div, point,
    prelude::FluentBuilder as _, px,
};
use gpui_base::Placement;
use native_theme::icons::{IconData, IconRole};
use native_theme::{IconStated, MarkShape, ResolvedTheme, TabInteraction, TabLayout, WidgetState};

use crate::icons::{themed_role_data, themed_role_data_in};
use crate::widgets::dim::Dim;
use crate::widgets::{Mark, ThemeSource};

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

/// The wait from a press on a notebook's scroll button to its first repeat
/// under `tab.interaction` `GtkNotebook`: about 500 ms (gnome-black-box.md
/// GN-81b: 500.4 to 574.0 ms read under load, 13 of 16 within 500.4 to
/// 510.9; native-theme `TabInteraction::GtkNotebook`).
const PAGE_REPEAT_DELAY: Duration = Duration::from_millis(500);

/// The wait between a held notebook scroll button's repeats after the
/// first under `tab.interaction` `GtkNotebook`: about 250 ms
/// (gnome-black-box.md GN-81b: from 249.8 ms, 75 of 100 within 250.0 to
/// 260).
const PAGE_REPEAT_INTERVAL: Duration = Duration::from_millis(250);

/// The debug selector of the button that scrolls the strip back, towards
/// its first tab.
pub(crate) const SCROLL_BACK_SELECTOR: &str = "native-tab-scroll-back";

/// The debug selector of the button that scrolls the strip forward,
/// towards its last tab.
pub(crate) const SCROLL_FORWARD_SELECTOR: &str = "native-tab-scroll-forward";

/// The debug selector of the box holding the chosen icon set's NavBack or
/// NavForward, core's icon for the set ([`NavArrow`]), in a scroll button
/// where no mark is drawn ([`ButtonsLook`]).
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
    /// where the three are stated; else the chosen icon set's NavBack or
    /// NavForward, core's own icon for the set ([`NavArrow`]), not
    /// gpui-component's chevrons.
    arrow: Option<(MarkShape, Pixels, Pixels)>,
    /// `tab.scroll_arrow`'s size where stated: the icon is laid at it where
    /// no mark is drawn (adwaita's 16, GN-77).
    size: Option<Pixels>,
    /// The arrow's colour at rest, under the pointer, pressed and at an end
    /// of the strip, where `tab.scroll_arrow` states it, at its opacity.
    pub(crate) colours: [Option<Hsla>; 4],
    /// Whether a press steps as `QTabBar`'s and a held one repeats
    /// (`tab.interaction` `QTabBar`).
    qt: bool,
    /// Whether a press on a notebook's button makes another tab current as
    /// GTK's notebook's does (`tab.interaction` `GtkNotebook`, GN-81),
    /// not scrolls the strip by a tab ([`Press`]).
    pages: bool,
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
        let dim = Dim::of(r);
        let ground_at = |at| crate::fill_color(&dim.part(at, |s| r.tab.scroll_button(s)));
        let part = r.tab.scroll_button(base);
        let width = part.min_size[0]
            .and_then(crate::widgets::length)
            .filter(|width| f32::from(*width) > 0.0)?;
        let ground = [base, base | WidgetState::DISABLED].map(ground_at);
        let lit = [base | WidgetState::HOVER, base | WidgetState::PRESSED].map(ground_at);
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
            let icon = dim.icon(at, |s| r.tab.scroll_arrow(s));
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
            pages: r.tab.interaction == Some(TabInteraction::GtkNotebook),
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
/// not repeat. `held` keeps the repeat; `stepped` runs after each step (the
/// bar drawn again).
pub(crate) fn buttons(
    look: &ButtonsLook,
    scroll: &ScrollHandle,
    total: usize,
    rtl: bool,
    inert: bool,
    held: &Entity<Option<Task<()>>>,
    stepped: std::rc::Rc<dyn Fn(&mut App)>,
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
            let (scroll, held, stepped) = (scroll.clone(), held.clone(), stepped.clone());
            move |_: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                if !press(&scroll, total, rtl, forward, back_inset) {
                    return;
                }
                stepped(cx);
                if !repeats {
                    return;
                }
                let (repeated, stepped) = (scroll.clone(), stepped.clone());
                let repeat = window.spawn(cx, async move |cx| {
                    let mut wait = REPEAT_DELAY;
                    loop {
                        cx.background_executor().timer(wait).await;
                        wait = REPEAT_INTERVAL;
                        let moved = cx.update(|_, cx| {
                            let moved = press(&repeated, total, rtl, forward, back_inset);
                            if moved {
                                stepped(cx);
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

/// A scroll button's arrow where no mark is drawn: `role`'s icon
/// (`IconRole::NavBack` or `NavForward`) of the installed theme's icon set
/// and icon theme, as core names it for the set
/// (`native_theme::icons::icon_name`; Material's `arrow_back`), drawn as a
/// mask in the text colour at `size` (`tab.scroll_arrow`'s size where
/// stated, else the text's), as gpui-component draws an `Icon`; a raster
/// icon (an SF Symbol, a Segoe glyph) as the image the set gives, at
/// `size`, as iced and egui draw it. Nothing where no theme is installed or
/// the set has no such icon.
struct NavArrow {
    role: IconRole,
    size: Option<Pixels>,
}

/// A scroll arrow's icon asked for: the theme shown, the role and the size.
type NavArrowKey = (Option<(u64, bool)>, IconRole, Option<u32>);

/// A scroll arrow's icon loaded: an SVG, drawn as a mask in the text
/// colour, or the image of a raster one.
#[derive(Clone)]
pub(crate) enum ArrowIcon {
    Svg(Arc<[u8]>),
    Raster(gpui::ImageSource),
}

impl ArrowIcon {
    /// `role`'s icon of `r`'s set at `size`. An SVG is loaded in the text
    /// colour made opaque, as the mask's tint lays its alpha; an image is
    /// drawn as it is and keeps the alpha in it.
    pub(crate) fn load(r: &ResolvedTheme, role: IconRole, size: Option<u32>) -> Option<Self> {
        let opaque = r.colors.window.foreground.map(|text| text.with_alpha(1.0));
        match themed_role_data_in(r, role, size, opaque)? {
            svg @ IconData::Svg(_) => Self::of(svg),
            _ => Self::of(themed_role_data(r, role, size)?),
        }
    }

    /// `data` as an arrow draws it; `None` where it is neither an SVG nor
    /// an image gpui takes.
    pub(crate) fn of(data: IconData) -> Option<Self> {
        match data {
            IconData::Svg(bytes) => Some(Self::Svg(Arc::<[u8]>::from(bytes.as_ref()))),
            data @ IconData::Rgba(_) => {
                crate::icons::into_image_source(data, None, None).map(Self::Raster)
            }
            _ => None,
        }
    }
}

/// The scroll arrows' icons loaded, by the theme shown, the role and the
/// size asked: each loaded once, those of a theme no longer shown dropped.
#[derive(Default)]
pub(crate) struct NavArrows(pub(crate) HashMap<NavArrowKey, Option<ArrowIcon>>);

impl gpui::Global for NavArrows {}

impl RenderOnce for NavArrow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let asked = self.size.map(|size| f32::from(size).ceil().max(1.0) as u32);
        let key = (crate::widgets::frame::theme_shown(cx), self.role, asked);
        let held = cx
            .try_global::<NavArrows>()
            .and_then(|arrows| arrows.0.get(&key).cloned());
        let icon = match held {
            Some(icon) => icon,
            None => {
                let icon = ThemeSource::of(cx)
                    .and_then(|ThemeSource::Next(r)| ArrowIcon::load(r, self.role, asked));
                let arrows = &mut cx.default_global::<NavArrows>().0;
                arrows.retain(|held, _| held.0 == key.0);
                arrows.insert(key, icon.clone());
                icon
            }
        };
        // The name core gives the icon in the set, which a test reads.
        let name = ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| {
            native_theme::icons::icon_name(self.role, r.icons.set)
        });
        div().flex_none().children(icon.map(|icon| {
            let drawn = match icon {
                ArrowIcon::Svg(svg) => gpui_component::Icon::empty()
                    .data(&svg)
                    .when_some(self.size, |icon, size| icon.size(size))
                    .into_any_element(),
                ArrowIcon::Raster(image) => gpui::img(image)
                    .flex_none()
                    .when_some(self.size, |image, size| image.size(size))
                    .into_any_element(),
            };
            div()
                .flex_none()
                .when_some(name, |icon, name| {
                    icon.debug_selector(move || format!("native-tab-arrow-{name}"))
                })
                .child(drawn)
        }))
    }
}

into_element!(NavArrow);

/// One scroll button's box, the back one or the `forward` one, `enabled`
/// or not, with no press: as high as what holds it, `look`'s width, at the
/// right of it where it is the forward one left to right or the back one
/// right to left, else at its left; its ground and its arrow's colour from
/// `look`, enabled or at an end of the strip, and enabled, under the
/// pointer and pressed, those states' arrow colour and ground where stated.
/// The arrow points to the button's own end: [`Mark`] turns an arrow to
/// one side to the other from right to left, and the icon's role is chosen
/// so.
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
        // The chosen set's NavForward and NavBack, core's own icons for the
        // set (ruling R-1, as egui and iced draw them), empty where the set
        // has no such icon.
        None => div()
            .flex_none()
            .debug_selector(|| SCROLL_ARROW_SELECTOR.into())
            .child(NavArrow {
                role: if forward != rtl {
                    IconRole::NavForward
                } else {
                    IconRole::NavBack
                },
                size: look.size,
            })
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

/// Which end of a notebook's strip of whole tabs is held to a tab
/// ([`Paging::anchor`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Anchor {
    /// The tab at the strip's leading end: it and the tabs after it are
    /// laid, as many as fit whole.
    Lead(usize),
    /// The tab at the strip's trailing end: it and the tabs before it are
    /// laid back from it, as many as fit whole.
    Trail(usize),
}

impl Anchor {
    /// Whether the strip lays the tab at `ix`: from the tab at its leading
    /// end on, or up to the one at its trailing end.
    pub(crate) fn lays(self, ix: usize) -> bool {
        match self {
            Self::Lead(first) => ix >= first,
            Self::Trail(last) => ix <= last,
        }
    }

    /// Whether the strip lays its tabs back from its trailing end, last
    /// first.
    pub(crate) fn lays_back(self) -> bool {
        matches!(self, Self::Trail(_))
    }
}

impl Default for Anchor {
    /// The strip at its start, its first tab at its leading end.
    fn default() -> Self {
        Self::Lead(0)
    }
}

/// Where a strip of whole tabs stands under `tab.layout` `GtkNotebook`
/// ([`paging_probe`], [`end_buttons`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Paging {
    /// Whether the tabs overflowed the bar, so the strip shows whole tabs
    /// between a scroll button at each end.
    pub(crate) shown: bool,
    /// The height of the strip's one row of tabs while the buttons are
    /// shown: the tallest tab shown, read after the strip's layout.
    pub(crate) line: Option<f32>,
    /// The tab the strip is held to, at its leading or its trailing end.
    pub(crate) anchor: Anchor,
    /// The first and the last tab shown, read after the strip's layout;
    /// `None` before it has been read since the strip last moved.
    pub(crate) seen: Option<(usize, usize)>,
    /// The current tab the strip last followed ([`Paging::follow`]).
    pub(crate) followed: Option<usize>,
}

impl Paging {
    /// The strip of `total` tabs, as many as the bar now holds: where tabs
    /// were removed past the one it is held to, it is held to the last tab
    /// instead and read again, so it lays tabs and its buttons go where
    /// those left fit; with no tab, no buttons.
    pub(crate) fn within(self, total: usize) -> Self {
        let Some(last) = total.checked_sub(1) else {
            return Self::default();
        };
        let anchor = match self.anchor {
            Anchor::Lead(first) if first > last => Anchor::Lead(last),
            Anchor::Trail(held) if held > last => Anchor::Trail(last),
            anchor => anchor,
        };
        let seen = self
            .seen
            .filter(|&(_, end)| end <= last && anchor == self.anchor);
        Self {
            anchor,
            seen,
            followed: self.followed.filter(|followed| *followed <= last),
            ..self
        }
    }

    /// The strip once the current tab is `selected` of `total`: where that
    /// tab was not shown, it moves by whole tabs as far as puts the tab in
    /// the slot at the end it came in from, held to it at its leading end
    /// where it lay before the first tab shown and at its trailing end
    /// where it lay past the last; a tab already shown moves nothing
    /// (native-theme `TabLayout::GtkNotebook`, "The strip's motion";
    /// gnome-black-box.md GN-81a, GN-81e). The move is laid in the frame
    /// that draws the new current tab, with no animation (GN-81f). Before
    /// the strip has been read since it last moved, it waits for that.
    pub(crate) fn follow(self, selected: usize, total: usize) -> Self {
        if !self.shown || selected >= total || self.followed == Some(selected) {
            return self;
        }
        let anchor = match self.seen {
            Some((first, _)) if selected < first => Anchor::Lead(selected),
            Some((_, last)) if selected > last => Anchor::Trail(selected),
            Some(_) => self.anchor,
            None => return self,
        };
        Self {
            anchor,
            seen: if anchor == self.anchor {
                self.seen
            } else {
                None
            },
            followed: Some(selected),
            ..self
        }
    }

    /// The strip moved by one tab towards its end (`forward`) or its start,
    /// the current tab kept, by a press that scrolls it: the tab after the
    /// last one shown put at its trailing end, or the one before the first
    /// at its leading end; `None` at that end, or before the strip has been
    /// read.
    fn scrolled(self, forward: bool, total: usize) -> Option<Self> {
        let (first, last) = self.seen?;
        let anchor = if forward {
            Anchor::Trail(last.checked_add(1).filter(|next| *next < total)?)
        } else {
            Anchor::Lead(first.checked_sub(1)?)
        };
        Some(Self {
            anchor,
            seen: None,
            ..self
        })
    }

    /// Whether a press that scrolls the strip ([`Paging::scrolled`]) can
    /// move it towards its end (`forward`) or its start, of `total` tabs: a
    /// tab lies past the last one shown, or before the first. The tab it is
    /// held to is known at once; the other end once the strip has been
    /// read.
    fn can_scroll(self, forward: bool, total: usize) -> bool {
        match (forward, self.anchor, self.seen) {
            (false, Anchor::Lead(first), _) => first > 0,
            (true, Anchor::Trail(last), _) => last.saturating_add(1) < total,
            (false, _, Some((first, _))) => first > 0,
            (true, _, Some((_, last))) => last.saturating_add(1) < total,
            (_, _, None) => false,
        }
    }
}

/// The tab a left press on a notebook's forward scroll button (`forward`)
/// or its back one makes current from `from` of `total` under
/// `tab.interaction` `GtkNotebook`: the next or the previous, never going
/// round, so `None` at that end, where the button is disabled
/// (gnome-black-box.md GN-81a).
pub(crate) fn page_step(from: usize, total: usize, forward: bool) -> Option<usize> {
    let to = if forward {
        from.checked_add(1)
    } else {
        from.checked_sub(1)
    };
    to.filter(|to| *to < total)
}

/// How far below the strip's bottom a tab's top may lie by a float's slack
/// and still count as on the strip's row.
const ROW_SLACK: f32 = 1.0e-3;

/// A layer of no size, laid after the strip whose layout `laid` tracks,
/// which reads after it where the strip of `total` tabs stands under
/// `tab.layout` `GtkNotebook` and stores it in `paging`, asking for the
/// next frame where it changed. With no buttons shown, the buttons come
/// where the tabs overflow the strip ([`Strip::read`]), the row as high as
/// the strip was. With them, the strip lays the tabs from the one it is
/// held to ([`Paging::anchor`]) in rows of whole tabs, the first row alone
/// in view ([`Paging::line`] high), each row's tabs widened to share it: a
/// tab whose top lies at the strip's bottom or past it is in a later row,
/// and the first row's tabs are the ones shown ([`Paging::seen`]). The
/// buttons go where every tab is shown and the room `freed` (the buttons'
/// less the bar's padding laid in their place, [`ButtonsLook::freed`]) is
/// not negative, so the tabs then fit at their own widths. Where every tab
/// from the one held to on fits and tabs are left out at the other end,
/// as a wider bar gives, the strip is held at that end instead, which lays
/// those too.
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
            line: Some(f32::from(laid.bounds().size.height)).filter(|line| *line > 0.0),
            ..Paging::default()
        },
        _ => now,
    }
}

/// [`paging_probe`] with the buttons shown: the strip's children are the
/// tabs [`Anchor::lays`], in order from the one it is held to.
fn paged(laid: &ScrollHandle, total: usize, now: Paging, freed: f32) -> Paging {
    let bottom = f32::from(laid.bounds().bottom());
    let laid_tabs = match now.anchor {
        Anchor::Lead(first) => total.saturating_sub(first),
        Anchor::Trail(last) => last.saturating_add(1).min(total),
    };
    let Some(tabs) = (0..laid_tabs)
        .map(|child| {
            laid.bounds_for_item(child)
                .map(|tab| (f32::from(tab.top()), f32::from(tab.size.height)))
        })
        .collect::<Option<Vec<(f32, f32)>>>()
    else {
        return now;
    };
    let row = tabs
        .iter()
        .take_while(|&&(top, _)| top < bottom - ROW_SLACK)
        .count();
    if row == 0 {
        return now;
    }
    let past_first = row.saturating_sub(1);
    let seen = match now.anchor {
        Anchor::Lead(first) => (first, first.saturating_add(past_first)),
        Anchor::Trail(last) => (last.saturating_sub(past_first), last),
    };
    let last = total.saturating_sub(1);
    if seen == (0, last) && freed >= 0.0 {
        return Paging::default();
    }
    if row == laid_tabs {
        let other_end = match now.anchor {
            Anchor::Lead(first) if first > 0 => Some(Anchor::Trail(last)),
            Anchor::Trail(held) if held < last => Some(Anchor::Lead(0)),
            _ => None,
        };
        if let Some(anchor) = other_end {
            return Paging {
                anchor,
                seen: None,
                ..now
            };
        }
    }
    let line = tabs
        .iter()
        .take(row)
        .map(|&(_, height)| height)
        .fold(0.0_f32, f32::max);
    Paging {
        shown: true,
        line: if line > 0.0 { Some(line) } else { now.line },
        seen: Some(seen),
        ..now
    }
}

/// The two buttons at the ends of a strip of whole tabs under
/// `tab.layout` `GtkNotebook`, each as high as the bar and `look`'s width,
/// over the first and the last tab shown by [`UNDER_BUTTON`]: the back one
/// at the strip's leading end, the forward one at its trailing end, each
/// arrow pointing to its own end in both directions (gnome-black-box.md
/// GN-77; [`button_box`]), and a layer of no size by which a left release
/// anywhere ends a held press. Both buttons are disabled on a bar that is
/// `inert`, and take no press.
///
/// Under `tab.interaction` `GtkNotebook` (gnome-black-box.md GN-81) a press
/// pages ([`Press::page`]): the back button is disabled, its arrow at
/// `DISABLED`'s colour, while the first tab is current, the forward one
/// while the last is, and both on a bar with no handler that makes a tab
/// current, where a press changes none. Under any other rule a left press scrolls the strip
/// by a tab, the current tab kept ([`Press::scroll`]), and the button is
/// disabled whose end the strip shows ([`Paging::can_scroll`]).
pub(crate) fn end_buttons(
    look: &ButtonsLook,
    now: Paging,
    rtl: bool,
    inert: bool,
    press: &Press,
) -> [AnyElement; 3] {
    let pages = look.pages;
    let button = |forward: bool| {
        let enabled = !inert
            && if pages {
                press.on_click.is_some()
                    && page_step(press.selected, press.total, forward).is_some()
            } else {
                now.can_scroll(forward, press.total)
            };
        let on_press = {
            let press = press.clone();
            move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| {
                if pages {
                    press.page(forward, event.button, window, cx);
                } else if event.button == MouseButton::Left {
                    press.scroll(forward, cx);
                }
            }
        };
        button_box(look, forward, rtl, enabled)
            .occlude()
            .when(!inert, |button| button.on_any_mouse_down(on_press))
            .into_any_element()
    };
    [
        button(false),
        button(true),
        release_ends(&press.held).into_any_element(),
    ]
}

/// What a press on a notebook's scroll button reaches ([`end_buttons`]).
#[derive(Clone)]
pub(crate) struct Press {
    /// The current tab as the bar was last drawn.
    pub(crate) selected: usize,
    /// How many tabs the bar holds.
    pub(crate) total: usize,
    /// The current tab a held button steps from: the bar's, kept as each
    /// frame draws it, and the one a step last made current.
    pub(crate) current: Entity<usize>,
    /// How many tabs the bar holds as each frame draws it: a held button
    /// steps within them.
    pub(crate) count: Entity<usize>,
    /// The application's handler that makes a tab current; without one no
    /// press changes the current tab.
    pub(crate) on_click: Option<super::TabClick>,
    /// The tabs' focus probes, in tab order: the one of the current tab
    /// takes the focus a press gives the notebook.
    pub(crate) probes: Vec<FocusHandle>,
    /// Where the strip stands.
    pub(crate) paging: Entity<Paging>,
    /// A held button's repeat, ended by a left release anywhere.
    pub(crate) held: Entity<Option<Task<()>>>,
    /// The view drawn again after a press.
    pub(crate) view: EntityId,
}

impl Press {
    /// A press of `button` on the forward scroll button (`forward`) or the
    /// back one under `tab.interaction` `GtkNotebook` (native-theme
    /// `TabInteraction::GtkNotebook`, gnome-black-box.md GN-81a to GN-81c):
    /// a left press makes the next tab current, or the previous one, at the
    /// press, never going round ([`page_step`]), and held repeats
    /// ([`Press::hold`]); a right press makes the last tab current, or the
    /// first; a middle press changes no tab. Every press of the three, on a
    /// disabled button too, gives the focus to the notebook, on its current
    /// tab, the new one where the press made one current: to that tab's
    /// focus probe, so the buttons themselves never hold it, and as no key
    /// moved it, no ring is drawn (`focus_followed_key`). The press goes to
    /// nothing under the buttons.
    fn page(&self, forward: bool, button: MouseButton, window: &mut Window, cx: &mut App) {
        let from = *self.current.read(cx);
        let last = self.total.saturating_sub(1);
        let to = match button {
            MouseButton::Left => page_step(from, self.total, forward),
            MouseButton::Right => Some(if forward { last } else { 0 }).filter(|to| *to != from),
            MouseButton::Middle => None,
            _ => return,
        };
        window.prevent_default();
        cx.stop_propagation();
        let to = to.filter(|_| self.on_click.is_some());
        if let Some(probe) = self.probes.get(to.unwrap_or(from)) {
            window.focus(probe, cx);
        }
        let Some(to) = to else {
            return;
        };
        self.select(to, window, cx);
        if button == MouseButton::Left {
            self.hold(forward, window, cx);
        }
    }

    /// `to` made current by the application's handler, the view drawn
    /// again.
    fn select(&self, to: usize, window: &mut Window, cx: &mut App) {
        let Some(on_click) = self.on_click.as_ref() else {
            return;
        };
        self.current.update(cx, |current, _| *current = to);
        cx.notify(self.view);
        on_click(&to, window, cx);
    }

    /// A held left press on the forward button (`forward`) or the back one
    /// repeats: [`PAGE_REPEAT_DELAY`] after the press the next step, then
    /// one every [`PAGE_REPEAT_INTERVAL`], each from the current tab and
    /// giving it the focus, until the strip's end, where it stops, or the
    /// button comes up (gnome-black-box.md GN-81b). The pointer moved off
    /// the arrow changes nothing: the repeat runs on, the arrow keeps its
    /// pressed look (gpui's `active` style, held to the release), and the
    /// release off it ends the repeat and steps no page (gnome-black-box.md
    /// GN-82a to GN-82c). Each step
    /// lies within the tabs the bar holds then.
    fn hold(&self, forward: bool, window: &mut Window, cx: &mut App) {
        let press = self.clone();
        let repeat = window.spawn(cx, async move |cx| {
            let mut wait = PAGE_REPEAT_DELAY;
            loop {
                cx.background_executor().timer(wait).await;
                wait = PAGE_REPEAT_INTERVAL;
                let stepped = cx.update(|window, cx| {
                    let from = *press.current.read(cx);
                    let total = *press.count.read(cx);
                    let Some(to) = page_step(from, total, forward) else {
                        return false;
                    };
                    if let Some(probe) = press.probes.get(to) {
                        window.focus(probe, cx);
                    }
                    press.select(to, window, cx);
                    true
                });
                if !matches!(stepped, Ok(true)) {
                    break;
                }
            }
        });
        self.held.update(cx, |held, _| *held = Some(repeat));
    }

    /// A left press on the forward button (`forward`) or the back one where
    /// the theme states no notebook's press: the strip scrolled by a tab,
    /// the current tab kept, as a scroll button of the connector's own
    /// scrolls on the press alone ([`Paging::scrolled`]).
    fn scroll(&self, forward: bool, cx: &mut App) {
        let total = self.total;
        let moved = self
            .paging
            .update(cx, |now, _| match now.scrolled(forward, total) {
                Some(next) => {
                    *now = next;
                    true
                }
                None => false,
            });
        if moved {
            cx.notify(self.view);
        }
    }
}

/// A layer of no size by which a left release anywhere ends the press
/// `held` keeps, heard before any element can take the release for itself.
fn release_ends(held: &Entity<Option<Task<()>>>) -> impl IntoElement {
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
