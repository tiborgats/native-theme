//! The leading icon of an open list's row: `combo_box.item_icon`, and what
//! it leaves unstated from the list's (kde-more.md K993, K1282).

use iced_core::{Padding, Rectangle, Size};
use native_theme::{IconStated, IconStyle, ResolvedTheme, WidgetState};

use super::ROW;
use crate::widgets::button::Icon;
use crate::widgets::mark::MarkPaint;

/// How the rows' icons look and lie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct IconLook {
    /// By [`ROW`]'s index.
    paints: [MarkPaint; 3],
    /// The icon's side, where stated; else the svg's own size.
    size: Option<f32>,
    /// From the icon to the row's text.
    gap: f32,
    /// What an icon adds to the content of its row
    /// (`combo_box.item_icon_room`).
    room: f32,
}

/// `combo_box.item_icon` at `state`, each of its size, colour, opacity and
/// rendering mode that is unstated `list.item_icon`'s at the same state, the
/// size `list.icon_size`.
fn style(r: &ResolvedTheme, state: WidgetState) -> IconStyle {
    let own = r.combo_box.item_icon(state);
    let mut icon = r.list.item_icon(state);
    if let Some(size) = r.list.icon_size {
        icon.size = size;
        icon.stated |= IconStated::SIZE;
    }
    let states = |bit| own.stated.contains(bit);
    if states(IconStated::SIZE) {
        icon.size = own.size;
    }
    if states(IconStated::COLOR) {
        icon.color = own.color;
    }
    if states(IconStated::OPACITY) {
        icon.opacity = own.opacity;
    }
    if states(IconStated::RENDERING_MODE) {
        icon.rendering_mode = own.rendering_mode;
    }
    icon.stated |= own.stated;
    icon
}

impl IconLook {
    pub(super) fn of(r: &ResolvedTheme) -> Self {
        let c = &r.combo_box;
        let length = |value: Option<f32>| value.filter(|v| v.is_finite() && *v >= 0.0);
        let rest = style(r, WidgetState::NONE);
        Self {
            paints: ROW.map(|state| MarkPaint::of(&style(r, state))),
            size: Some(rest.size).filter(|size| {
                rest.stated.contains(IconStated::SIZE) && size.is_finite() && *size > 0.0
            }),
            gap: length(c.item_icon_text_gap)
                .or(length(r.list.icon_text_gap))
                .unwrap_or_default(),
            room: length(c.item_icon_room).unwrap_or_default(),
        }
    }

    /// The size an icon whose svg is `own` large is drawn in.
    pub(super) fn size(&self, own: Size) -> Size {
        match self.size {
            Some(side) => Size::new(side, side),
            None => own,
        }
    }

    /// The paint of the icon of a row at [`ROW`]'s index `at`.
    pub(super) fn paint(&self, at: usize) -> MarkPaint {
        self.paints.get(at).copied().unwrap_or_default()
    }

    /// From the start of an icon `size` large to its row's text.
    pub(super) fn advance(&self, size: Size) -> f32 {
        size.width + self.gap
    }

    /// The height of the content of a row with an icon `size` large and a
    /// text whose line is `line` high: the larger of the two, and what an
    /// icon adds.
    pub(super) fn content(&self, size: Size, line: f32) -> f32 {
        line.max(size.height) + self.room
    }
}

/// The rows' icons.
#[derive(Clone, Copy, Default)]
pub(crate) struct RowIcons<'b> {
    /// Each option's; empty where the application gives none.
    pub(super) icons: &'b [Option<Icon>],
    /// Each option's icon's size, an option without one none.
    pub(super) sizes: &'b [Size],
}

impl<'b> RowIcons<'b> {
    /// Row `index`'s icon and its size.
    pub(super) fn of(&self, index: usize) -> Option<(&'b Icon, Size)> {
        let icon = self.icons.get(index)?.as_ref()?;
        Some((icon, self.sizes.get(index).copied()?))
    }

    /// Whether any row has one.
    pub(super) fn any(&self) -> bool {
        self.icons.iter().any(Option::is_some)
    }
}

/// Where an icon `size` large stands in `row`, whose content lies inside
/// `pad`: at the content's leading end, centred down it.
pub(super) fn place(row: Rectangle, pad: Padding, size: Size, rtl: bool) -> Rectangle {
    Rectangle {
        x: if rtl {
            row.x + row.width - pad.right - size.width
        } else {
            row.x + pad.left
        },
        y: row.y + pad.top + (row.height - pad.top - pad.bottom - size.height) / 2.0,
        width: size.width,
        height: size.height,
    }
}
