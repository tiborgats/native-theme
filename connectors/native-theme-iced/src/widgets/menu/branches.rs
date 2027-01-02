//! The submenus open from a context menu's rows, which `iced_aw`'s
//! `ContextMenu` has none of: each a panel of the crate's rows laid beside
//! the row it opened from, as `iced_aw` lays a bar's submenus, and opened
//! and closed by the pointer with a bar's waits
//! ([`super::ContextLed`] leads them).

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use iced_core::time::Instant;
use iced_core::widget::Tree;
use iced_core::{Element, Point, Rectangle, Size, Theme};

use super::MenuLook;
use super::scrolled::Scroll;

/// Builds the submenu the rows given lead to, outermost first, its rows
/// scrolled by the scroll given; `None` where a row opens none.
pub(super) type Build<'a, Message, Renderer> = Rc<
    dyn Fn(&[usize], &Rc<RefCell<Scroll>>) -> Option<Element<'a, Message, Theme, Renderer>> + 'a,
>;

/// An open submenu as the context menu keeps it between events: the row it
/// opened from, where the pointer last was on that row, its rows' states
/// and its scroll.
#[derive(Debug)]
pub(super) struct Branch {
    pub(super) row: usize,
    pub(super) from: Option<Point>,
    pub(super) tree: Tree,
    pub(super) scroll: Rc<RefCell<Scroll>>,
}

/// A wait that starts at the first redraw after the pointer moved and ends
/// at a redraw `long` later.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Since(Option<Instant>);

/// What a [`Since`] asks for at an event.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Waited {
    /// It is over.
    Over,
    /// A redraw at this time, or at once where none has started it.
    Redraw(Option<Instant>),
}

impl Since {
    /// The wait of `long` at a redraw at `now`, `None` at another event.
    pub(super) fn at(&mut self, now: Option<Instant>, long: Duration) -> Waited {
        let Some(now) = now else {
            return Waited::Redraw(self.0.and_then(|since| since.checked_add(long)));
        };
        let start = *self.0.get_or_insert(now);
        if now.saturating_duration_since(start) >= long {
            Waited::Over
        } else {
            Waited::Redraw(start.checked_add(long))
        }
    }
}

/// Where the submenu `size` large of the row laid at `row` opens in an
/// overlay `bounds` large, its panel's padding and line above its first row
/// `above`, as `iced_aw` places a bar's submenu: `menu.submenu_offset`'s
/// first number from the row's far side, right of it or, from right to left
/// (`look.rtl`), left of it, and on the other side where there is more room
/// there and too little here; its first row level with the row, or
/// `submenu_offset`'s second number below it ([`MenuLook::submenu_top`]);
/// moved up, and sideways, as far as keeps it in the overlay.
pub(super) fn branch_place(
    look: &MenuLook,
    row: Rectangle,
    above: f32,
    size: Size,
    bounds: Size,
) -> Point {
    let offset = (look.submenu_offset)
        .map(|[x, _]| x)
        .filter(|x| x.is_finite())
        .unwrap_or_default();
    let (left, right) = (row.x, bounds.width - row.x - row.width);
    let wanted = size.width + offset;
    let to_right = if look.rtl {
        right > left && wanted > left
    } else {
        !(left > right && wanted > right)
    };
    let x = if to_right {
        row.x + row.width + offset
    } else {
        row.x - wanted
    };
    let kept = |at: f32, long: f32, room: f32| at.min(room - long).max(0.0);
    Point::new(
        kept(x, size.width, bounds.width),
        kept(row.y - above, size.height, bounds.height),
    )
}
