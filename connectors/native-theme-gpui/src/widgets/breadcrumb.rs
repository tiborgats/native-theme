//! `Breadcrumb` (0.8.3 spec, the gpui part, G17): a path as a row of items
//! in a bar, drawn from `breadcrumb.container`, `breadcrumb.item` and
//! `breadcrumb.item_label`, with the theme's arrow between them.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Hsla, InteractiveElement as _, IntoElement,
    ParentElement as _, Pixels, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::{LayoutDirection, LogicalStyledExt as _, Placement};
use gpui_component::{Icon, IconName, StyledExt as _};
use native_theme::{IconStated, MarkShape, PartStyle, ResolvedTheme, WidgetState};

use super::button::bands_inside;
use super::dim::Dim;
use super::frame::padding_inside;
use super::{
    A11yDisabled, FrameParts, LabelFont, Mark, OwnTrigger, PartFrame, RingHomes, ThemeSource,
    focus_seen,
};
use crate::{Mapped, Unmapped};

/// The group an item's text takes its hovered colour from.
const GROUP: &str = "native-crumb";

/// The size of the arrow where the theme leaves it unstated:
/// gpui-component's, `size_3p5` (`breadcrumb.rs`, `BreadcrumbSeparator`).
const ARROW: gpui::Rems = gpui::rems(0.875);

/// The homes of `breadcrumb.item`'s own focus indicator.
const RING: RingHomes = RingHomes {
    kind: "breadcrumb.item(FOCUSED).focus.kind",
    stroke: "breadcrumb.item(FOCUSED).focus.stroke.color",
    inner_stroke: "breadcrumb.item(FOCUSED).focus.inner_stroke.color",
    corners: "breadcrumb.item(FOCUSED).focus.corners",
    offset: "breadcrumb.item(FOCUSED).focus.offset",
};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One item of a [`Breadcrumb`].
pub struct BreadcrumbItem {
    label: SharedString,
    on_click: Option<ClickHandler>,
    disabled: bool,
}

impl BreadcrumbItem {
    /// An item saying `label`.
    #[must_use]
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            on_click: None,
            disabled: false,
        }
    }

    /// What a click on it and Enter do; without it the item is no Tab stop.
    #[must_use]
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }

    /// A disabled item is inert and no Tab stop, and it is dimmed, the bar
    /// and its arrows not.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<T: Into<SharedString>> From<T> for BreadcrumbItem {
    fn from(label: T) -> Self {
        Self::new(label)
    }
}

/// A path as a row of items, the last one where the path ends:
/// `breadcrumb.container` in a [`PartFrame`] that answers the pointer as a
/// whole, with each item as high as the bar in `breadcrumb.item`, at rest,
/// hovered and pressed, the last at SELECTED, and the theme's arrow
/// (`marks.arrow`, in the item's text colour, at `combo_box.chevron`'s size
/// and stroke) in the middle of `breadcrumb.arrow_room` between two.
///
/// Each item with a handler is a link on gpui-base's `Link`: a Tab stop
/// that a click and Enter activate, drawn at FOCUS_VISIBLE while it has the
/// focus from a key, with the theme's focus ring only where the theme
/// states no such look. The bar does not light up with it, as KDE's does
/// not (not measured). Its size is the
/// resting one's in every state; right to left it is mirrored. A path longer
/// than its place is cut off at its start, so its last item stays in view.
///
/// Without a native theme, and where the theme leaves the breadcrumb
/// unstated, it is gpui-component's `Breadcrumb`.
pub struct Breadcrumb {
    id: ElementId,
    items: Vec<BreadcrumbItem>,
    style: StyleRefinement,
}

impl Breadcrumb {
    /// An empty path named `id`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds an item at the end.
    #[must_use]
    pub fn child(mut self, item: impl Into<BreadcrumbItem>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Adds items at the end.
    #[must_use]
    pub fn children(mut self, items: impl IntoIterator<Item = impl Into<BreadcrumbItem>>) -> Self {
        self.items.extend(items.into_iter().map(Into::into));
        self
    }

    fn fallback(self) -> AnyElement {
        use gpui_component::breadcrumb::{Breadcrumb as Upstream, BreadcrumbItem as UpstreamItem};
        Upstream::new()
            .id(self.id)
            .children(self.items.into_iter().map(|item| {
                UpstreamItem::new(item.label)
                    .disabled(item.disabled)
                    .when_some(item.on_click, |item, f| {
                        item.on_click(move |event, window, cx| f(event, window, cx))
                    })
            }))
            .refine_style(&self.style)
            .into_any_element()
    }
}

impl Styled for Breadcrumb {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the bar paints and its arrow, from `BreadcrumbWidget`.
struct BarLook {
    parts: FrameParts,
    room: Pixels,
    colour: Hsla,
    /// `marks.arrow`, its size and its stroke, where all three are stated.
    arrow: Option<(MarkShape, Pixels, Pixels)>,
    items: [CrumbLook; 2],
}

/// What an item paints at a state.
#[derive(Clone)]
struct CrumbLook {
    parts: FrameParts,
    rest: PartStyle,
    colour: Hsla,
    hovered: Hsla,
    font: LabelFont,
}

impl CrumbLook {
    fn of(r: &ResolvedTheme, state: WidgetState) -> Mapped<Self> {
        let b = &r.breadcrumb;
        let dim = Dim::of(r);
        let parts = FrameParts::pointed(state, |s| dim.part(s, |s| b.item(s)));
        PartFrame::answering("look", &parts, "breadcrumb.item")?;
        let label = b.item_label(state);
        let colour = |s| {
            let bar = super::dim::ground_of(r, [b.container(WidgetState::NONE)]);
            let dim = dim.on(s, bar, |s| b.item(s));
            let label = dim.text(s, |s| b.item_label(s));
            crate::text_color(&label, "breadcrumb.item_label.color")
        };
        Ok(Self {
            parts,
            rest: b.item(WidgetState::NONE),
            colour: colour(state)?,
            hovered: colour(state | WidgetState::HOVER)?,
            font: LabelFont::of(
                &label,
                r.typography.line_height_multiplier,
                "breadcrumb.item_label",
            )?,
        })
    }
}

impl BarLook {
    fn of(r: &ResolvedTheme) -> Mapped<Self> {
        let parts = FrameParts::pointed(WidgetState::NONE, |s| r.breadcrumb.container(s));
        PartFrame::answering("look", &parts, "breadcrumb.container")?;
        let items = [
            CrumbLook::of(r, WidgetState::NONE)?,
            CrumbLook::of(r, WidgetState::SELECTED)?,
        ];
        let chevron = r.combo_box.chevron(WidgetState::NONE);
        let size = chevron
            .stated
            .contains(IconStated::SIZE)
            .then(|| super::length(chevron.size))
            .flatten();
        let stroke = chevron
            .stated
            .contains(IconStated::STROKE_WIDTH)
            .then_some(chevron.stroke_width)
            .flatten()
            .and_then(super::length);
        Ok(Self {
            parts,
            room: r
                .breadcrumb
                .arrow_room
                .and_then(super::length)
                .ok_or(Unmapped("breadcrumb.arrow_room"))?,
            colour: items[0].colour,
            arrow: match (r.marks.arrow.clone(), size, stroke) {
                (Some(shape), Some(size), Some(stroke)) => Some((shape, size, stroke)),
                _ => None,
            },
            items,
        })
    }
}

impl RenderOnce for Breadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(look) = ThemeSource::of(cx).and_then(|t| t.look(BarLook::of)) else {
            return self.fallback();
        };
        let Ok(bar) = PartFrame::answering(
            (self.id.clone(), "bar"),
            &look.parts,
            "breadcrumb.container",
        ) else {
            return self.fallback();
        };
        let rest = &look.parts.rest;
        // A stated side lies inside the line; on an unstated one the items
        // reach the bar's edge (not measured).
        let mut room = crate::padding_of(rest);
        for (side, band) in room
            .iter_mut()
            .zip(bands_inside(rest, "breadcrumb.container"))
        {
            *side = side.map(|v| v + band.unwrap_or_default());
        }
        let [top, right, bottom, left] = room.map(|side| px(side.unwrap_or_default().max(0.0)));
        let least = rest.min_size.map(|side| side.and_then(super::length));
        let arrow = || {
            let mark = match &look.arrow {
                Some((shape, size, stroke)) => Mark::new(shape, *size, *stroke, look.colour)
                    .pointing(Placement::Right)
                    .into_any_element(),
                None => Icon::new(if LayoutDirection::global(cx).is_rtl() {
                    IconName::ChevronLeft
                } else {
                    IconName::ChevronRight
                })
                .size(ARROW.to_pixels(window.rem_size()))
                .text_color(look.colour)
                .into_any_element(),
            };
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .w(look.room)
                .debug_selector(|| "native-crumb-arrow".into())
                .child(mark)
        };
        let [plain, last_look] = &look.items;
        let last = self.items.len().saturating_sub(1);
        let mut row = Vec::new();
        for (ix, item) in self.items.into_iter().enumerate() {
            let is_last = ix == last;
            row.push(
                Crumb {
                    id: (self.id.clone(), format!("{ix}")).into(),
                    ix,
                    item,
                    last: is_last,
                    look: if is_last { last_look } else { plain }.clone(),
                }
                .into_any_element(),
            );
            if !is_last {
                row.push(arrow().into_any_element());
            }
        }
        let id = self.id.clone();
        div()
            .id(self.id)
            .debug_selector(move || format!("{id}"))
            .role(Role::Navigation)
            .flex()
            .min_w_0()
            .max_w_full()
            .child(
                bar.flex_1()
                    .flex()
                    .min_w_0()
                    .pt(top)
                    .pr(right)
                    .pb(bottom)
                    .pl(left)
                    .when_some(least[0], |bar, width| bar.min_w(width))
                    .when_some(least[1], |bar, height| bar.min_h(height))
                    .child(
                        // Laid from its end, so what does not fit is cut off
                        // at the path's start.
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_x_hidden()
                            .flex()
                            .items_stretch()
                            .map(|place| {
                                if LayoutDirection::global(cx).is_rtl() {
                                    place.justify_start()
                                } else {
                                    place.justify_end()
                                }
                            })
                            .child(
                                div()
                                    .flex_none()
                                    .min_w_full()
                                    .flex_row_dir(cx)
                                    .items_stretch()
                                    .children(row),
                            ),
                    ),
            )
            .refine_style(&self.style)
            .into_any_element()
    }
}

/// An item as it is drawn: a view of its own, which returns gpui-base's
/// `Link` itself, so that the focus the link keeps can be read
/// ([`Link`](super::Link) does the same).
struct Crumb {
    id: ElementId,
    ix: usize,
    item: BreadcrumbItem,
    last: bool,
    look: CrumbLook,
}

into_element!(Crumb);

impl RenderOnce for Crumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            ix,
            item,
            last,
            look,
        } = self;
        let live = !item.disabled && item.on_click.is_some();
        let base = ElementId::Name(SharedString::new_static(std::any::type_name::<
            gpui_base::Link,
        >()));
        let focus = window
            .with_id(base, |window| {
                window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
            })
            .read(cx)
            .clone();
        let focused = live && focus.is_focused(window);
        let seen = focus_seen((id.clone(), "focus-visible"), focused, window, cx);
        let fade = super::ring_fade::RingFade::of((id.clone(), "focus-ring"), window, cx);
        let state = if last {
            WidgetState::SELECTED
        } else {
            WidgetState::NONE
        } | if item.disabled {
            WidgetState::DISABLED
        } else {
            WidgetState::NONE
        };
        let theme = ThemeSource::of(cx);
        // A focus look of the item's own stands for the ring.
        let own = seen == Some(true)
            && theme.is_some_and(|ThemeSource::Next(r)| {
                let b = &r.breadcrumb;
                b.item(state | WidgetState::FOCUS_VISIBLE) != b.item(state)
            });
        let shown = if own {
            state | WidgetState::FOCUS_VISIBLE
        } else {
            state
        };
        let look = theme
            .filter(|_| {
                shown
                    != if last {
                        WidgetState::SELECTED
                    } else {
                        WidgetState::NONE
                    }
            })
            .and_then(|t| t.look(|r| CrumbLook::of(r, shown)))
            .unwrap_or(look);
        let ring = seen.filter(|_| !own).and_then(|by_key| {
            theme?.ring(
                by_key,
                OwnTrigger::KeyboardOnly,
                |r, s| r.breadcrumb.item(s | state),
                RING,
            )
        });
        let ring = fade.drawn(ring, window, cx);
        let [top, right, bottom, left] =
            padding_inside(&look.rest, [0.0; 4], "breadcrumb.item").map(px);
        let hovered = look.hovered;
        let label = look
            .font
            .text()
            // A text's colour is laid out: gpui gives it the hovered one
            // there only of an element with an id.
            .id("label")
            .whitespace_nowrap()
            .text_color(look.colour)
            .when(!item.disabled, |label| {
                label.group_hover(GROUP, move |s| s.text_color(hovered))
            })
            .child(item.label.clone());
        let frame = if item.disabled {
            PartFrame::new(&look.parts.rest, "breadcrumb.item")
        } else {
            PartFrame::answering((id.clone(), "box"), &look.parts, "breadcrumb.item")
        };
        // `CrumbLook::of` mapped the same parts.
        let frame = frame.ok().map(|frame| {
            let frame = frame
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .pt(top)
                .pr(right)
                .pb(bottom)
                .pl(left)
                .child(label);
            match ring {
                Some(ring) => ring.draw(frame, window),
                None => frame,
            }
        });
        let name = move || format!("native-crumb-{ix}");
        if !live {
            let inert = div()
                .id(id)
                .debug_selector(name)
                .group(GROUP)
                .role(Role::ListItem)
                .aria_label(item.label)
                .flex()
                .flex_none()
                .children(frame);
            return A11yDisabled::new(inert, item.disabled).into_any_element();
        }
        gpui_base::Link::new(id)
            .accessibility_label(item.label)
            .when_some(item.on_click, |link, f| {
                link.on_activate(move |event, window, cx| f(event, window, cx))
            })
            .debug_selector(name)
            .group(GROUP)
            .flex()
            .flex_none()
            .cursor_pointer()
            .children(frame)
            .into_any_element()
    }
}
