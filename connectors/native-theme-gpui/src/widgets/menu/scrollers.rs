//! A menu's scrollers under `menu.interaction` `QMenu` (native-theme
//! `MenuInteraction::QMenu`, `MenuWidget::scroller`, kde-more.md K823,
//! K1005): [`ScrollersLook`], [`scroller`] and [`step`].

use std::time::Duration;

use gpui::{
    AnyElement, Hsla, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    Styled as _, div, prelude::FluentBuilder as _, px,
};
use gpui_base::Placement;
use native_theme::{IconStated, MarkShape, PartStated, PartStyle, ResolvedTheme, WidgetState};

use crate::widgets::Mark;

/// How often the pointer resting on a scroller scrolls the rows a step:
/// about every 50 ms (kde-more.md K1005, read under load).
pub(super) const STEP_EVERY: Duration = Duration::from_millis(50);

/// The debug selector of the scroller at the top of the menu of `depth`.
pub(crate) fn up_selector(depth: usize) -> String {
    format!("native-menu-scroller-up-{depth}")
}

/// The debug selector of the scroller at the bottom of the menu of
/// `depth`.
pub(crate) fn down_selector(depth: usize) -> String {
    format!("native-menu-scroller-down-{depth}")
}

/// How far short of an edge a row's edge still counts as at it.
const EDGE: f32 = 0.01;

/// The scrollers' look, from `menu.scroller` and `menu.scroller_arrow`.
#[derive(Clone, Debug)]
pub(super) struct ScrollersLook {
    /// A scroller's height: `menu.scroller`'s `min_size[1]`.
    pub(super) height: f32,
    /// What a scroller covers the rows under it with: `menu.scroller`'s
    /// fill where it states one, else the panel's, the menu's ground (K1005:
    /// no fill of its own, the rows' text clipped under it).
    ground: Hsla,
    /// The arrow: `marks.arrow`, at `menu.scroller_arrow`'s size and
    /// stroke, where the three are stated; else gpui-component's chevron.
    arrow: Option<(MarkShape, Pixels, Pixels)>,
    /// The arrow's size, where `menu.scroller_arrow` states it.
    size: Option<Pixels>,
    /// The arrow's colour, where `menu.scroller_arrow` states it.
    colour: Option<Hsla>,
}

impl ScrollersLook {
    /// The scrollers of a menu whose panel is `panel` under `r`, where
    /// `menu.scroller` states its height and the ground it shows, its own
    /// fill or the panel's, is opaque; else `None`, and the menu scrolls
    /// in an area with scroll bars.
    pub(super) fn of(r: &ResolvedTheme, panel: &PartStyle) -> Option<Self> {
        let part = r.menu.scroller(WidgetState::NONE);
        let height = part
            .stated
            .contains(PartStated::MIN_SIZE)
            .then_some(part.min_size[1])
            .flatten()
            .filter(|height| height.is_finite() && *height > 0.0)?;
        let ground = crate::fill_color(&part)
            .filter(|fill| fill.a > 0.0)
            .or_else(|| crate::fill_color(panel))
            .filter(|fill| fill.a >= 1.0)?;
        let arrow = r.menu.scroller_arrow(WidgetState::NONE);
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
        Some(Self {
            height,
            ground,
            arrow: match (r.marks.arrow.clone(), size, stroke) {
                (Some(shape), Some(size), Some(stroke)) => Some((shape, size, stroke)),
                _ => None,
            },
            size,
            colour: arrow
                .stated
                .contains(IconStated::COLOR)
                .then(|| crate::icon_color(&arrow)),
        })
    }
}

/// A scroller over the rows' view, at its top (`up`) or its bottom, the
/// view's width wide and `look.height` high: the menu's ground over the
/// rows under it, and the arrow centred, pointing the way it scrolls.
pub(super) fn scroller(look: &ScrollersLook, up: bool, depth: usize) -> gpui::Stateful<gpui::Div> {
    let arrow: AnyElement = match &look.arrow {
        Some((shape, size, stroke)) => Mark::in_text_colour(shape, *size, *stroke)
            .pointing(if up {
                Placement::Top
            } else {
                Placement::Bottom
            })
            .into_any_element(),
        None => gpui_component::Icon::new(if up {
            gpui_component::IconName::ChevronUp
        } else {
            gpui_component::IconName::ChevronDown
        })
        .when_some(look.size, |icon, size| icon.size(size))
        .into_any_element(),
    };
    let selector = if up {
        up_selector(depth)
    } else {
        down_selector(depth)
    };
    div()
        .id((
            if up {
                "native-menu-scroller-up"
            } else {
                "native-menu-scroller-down"
            },
            depth,
        ))
        .absolute()
        .left_0()
        .right_0()
        .when(up, |scroller| scroller.top_0())
        .when(!up, |scroller| scroller.bottom_0())
        .h(px(look.height))
        .flex()
        .items_center()
        .justify_center()
        .bg(look.ground)
        .when_some(look.colour, |scroller, colour| scroller.text_color(colour))
        .debug_selector(move || selector)
        .child(arrow)
}

/// The rows' scroll after a step from `scrolled`, down (`down`) or up,
/// in a view `view` high that scrolls `end` at most, the rows lying at
/// `spans` (top and bottom, from the first row's top), under scrollers
/// `height` high (kde-more.md K1005): down, the next row the bottom
/// scroller hides, whole or in part, ends at the scroller's edge, the last
/// at the view's end; up, the row the top scroller hides starts at its
/// edge, the first at the view's start. Each step after the first moves a
/// row, the first only as far as brings a row's edge to the scroller's.
pub(crate) fn step(
    spans: &[(f32, f32)],
    scrolled: f32,
    view: f32,
    end: f32,
    height: f32,
    down: bool,
) -> f32 {
    if down {
        let edge = scrolled + view - height;
        let to = match spans.iter().find(|(_, bottom)| *bottom > edge + EDGE) {
            Some((_, bottom)) => bottom - (view - height),
            None => end,
        };
        to.max(scrolled).min(end)
    } else {
        let edge = scrolled + height;
        // The view's start where no row lies under the top scroller.
        let to = match spans.iter().rev().find(|(top, _)| *top < edge - EDGE) {
            Some((top, _)) => top - height,
            None => scrolled - edge,
        };
        to.min(scrolled).max(0.0)
    }
}

/// Whether a view scrolled `scrolled` of `end` shows its top scroller (`up`)
/// or its bottom one: the top one once it has scrolled, the bottom one
/// until it reaches its end (kde-more.md K1005).
pub(super) fn shown(scrolled: f32, end: f32, up: bool) -> bool {
    if up {
        scrolled > EDGE
    } else {
        scrolled < end - EDGE
    }
}
