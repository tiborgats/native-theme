//! The arrow at the end of a row of the Extra page's `iced_aw` menus that
//! opens a submenu: `iced_aw` draws none, and its rows are the application's
//! buttons. The connector's own menus (`widgets::menu`) draw theirs, in rows
//! it makes for its own panels alone.

use iced::advanced::text::Renderer as TextRenderer;
use iced::widget::Text;
use iced::widget::text::{LineHeight, Shaping};
use iced::{Element, Theme};
use native_theme::{Direction, IconStated, ResolvedTheme, WidgetState};
use native_theme_iced::widgets::{Turn, mark};

/// The arrow's side on `r`: `menu.submenu_arrow(NONE)`'s size where stated,
/// else the row's text size, as `widgets::menu` sizes the chevron it draws
/// then.
pub fn side(r: &ResolvedTheme) -> f32 {
    let arrow = r.menu.submenu_arrow(WidgetState::NONE);
    if arrow.stated.contains(IconStated::SIZE) && arrow.size.is_finite() && arrow.size > 0.0 {
        arrow.size
    } else {
        r.menu.item_label(WidgetState::NONE).size_px
    }
}

/// How far the arrow's end is from the row's on `r`, where the theme states
/// the arrow's column (`menu.arrow_column`), in whose middle the arrow
/// stands, over the row's trailing padding; `None` where it states none and
/// the arrow stands before that padding.
pub fn inset(r: &ResolvedTheme) -> Option<f32> {
    let [from, width] = r.menu.arrow_column?;
    Some((from + (width - side(r)) / 2.0).max(0.0))
}

/// The room a menu with a submenu keeps for the arrow after its widest
/// label, as `widgets::menu` does: none where the theme states the arrow's
/// column, else the arrow and `layout.widget_gap` before it.
pub fn room(r: &ResolvedTheme) -> f32 {
    match r.menu.arrow_column {
        Some(_) => 0.0,
        None => side(r) + r.layout.widget_gap.unwrap_or_default(),
    }
}

/// The arrow on `r`, as `widgets::menu` draws a row's at rest:
/// `menu.submenu_arrow_shape`, `marks.arrow` where that is unstated, in
/// `menu.submenu_arrow(NONE)`'s size, stroke and colour, pointing right,
/// left where the theme is right to left; the chevron of iced's icon font,
/// [`side`] tall in the row's text colour, where the theme states no mark or
/// not its size and line. An iced button tells its content no state, so the
/// mark keeps its colour at rest under the pointer.
pub fn view<'a, Message: 'a>(r: &ResolvedTheme) -> Element<'a, Message> {
    let rtl = r.context.direction == Direction::Rtl;
    let turn = if rtl { Turn::Left } else { Turn::Right };
    let style = r.menu.submenu_arrow(WidgetState::NONE);
    let drawn: Option<Element<'a, Message, Theme, iced::Renderer>> = r
        .menu
        .submenu_arrow_shape
        .as_ref()
        .or(r.marks.arrow.as_ref())
        .and_then(|shape| mark(shape, &style, "menu.submenu_arrow(NONE)", turn).ok());
    drawn.unwrap_or_else(|| {
        let chevron = if rtl {
            <iced::Renderer as TextRenderer>::SCROLL_LEFT_ICON
        } else {
            <iced::Renderer as TextRenderer>::SCROLL_RIGHT_ICON
        };
        let glyph: Text<'a, Theme, iced::Renderer> = Text::new(chevron.to_string());
        glyph
            .font(<iced::Renderer as TextRenderer>::ICON_FONT)
            .size(side(r))
            .line_height(LineHeight::Relative(1.0))
            .shaping(Shaping::Basic)
            .into()
    })
}
