//! The mark of an open drop-down's chosen row, where the theme places it
//! (`combo_box.item_check`, `combo_box.item_check_placement`).

use gpui::{
    AnyElement, App, Div, InteractiveElement as _, IntoElement as _, ParentElement as _,
    Styled as _, div, prelude::FluentBuilder as _, px,
};
use gpui_base::{LayoutDirection, LogicalStyledExt as _};
use gpui_component::{Icon, IconName, Sizable as _, Size};
use native_theme::{IconStated, ResolvedTheme, RowCheckPlacement, TextStyle, WidgetState};

use super::super::dim::Dim;
use super::super::{Mark, at_opacity, item_icon_opacity, laid_over, length};

/// The mark of a chosen row at `state`: `marks.check`, else gpui-component's
/// check, as `combo_box.item_check` states it, its size and its stroke width
/// else the check box's mark's, in the row's text colour where it states
/// none. What dims the row's text, its style `label` (`dim`, `opacity`),
/// dims a mark that states no disabled look of its own.
pub(super) fn mark(
    r: &ResolvedTheme,
    state: WidgetState,
    (dim, opacity): (Dim, Option<f32>),
    label: impl Fn(WidgetState) -> TextStyle,
) -> AnyElement {
    let own = |s: WidgetState| r.combo_box.item_check(s);
    let box_mark = r.checkbox.checkmark(WidgetState::NONE);
    let look = laid_over::mark(dim.mark(state, own, label), &box_mark);
    let has = |bit| look.stated.contains(bit);
    let size = length(look.size).filter(|_| has(IconStated::SIZE));
    let stroke = look.stroke_width.filter(|_| has(IconStated::STROKE_WIDTH));
    let faded = item_icon_opacity(opacity, own);
    let coloured = has(IconStated::COLOR);
    let colour = coloured.then(|| dim.inside(faded, crate::icon_color(&look)));
    // A stated colour holds the stated opacity already.
    let thin = (has(IconStated::OPACITY) && !coloured).then_some(look.opacity);
    let mark = match (r.marks.check.as_ref(), size, stroke.and_then(length)) {
        (Some(shape), Some(size), Some(stroke)) => match colour {
            Some(colour) => Mark::new(shape, size, stroke, colour),
            None => Mark::in_text_colour(shape, size, stroke),
        }
        .into_any_element(),
        _ => match size {
            Some(size) => Icon::new(IconName::Check).with_size(Size::Size(size)),
            None => Icon::new(IconName::Check).xsmall(),
        }
        .when_some(colour, |icon, colour| icon.text_color(colour))
        .into_any_element(),
    };
    let mark = at_opacity(div(), thin)
        .debug_selector(|| "native-drop-row-check".into())
        .flex()
        .flex_none()
        .child(mark);
    at_opacity(div(), faded)
        .flex_none()
        .child(mark)
        .into_any_element()
}

/// `content`, a row's icon and text, inside the `padding` (top, right,
/// bottom, left) of the row's box, which a stated margin insets from the
/// row, and the chosen row's `mark` where `place` says in that box: in the
/// room before every row's content, or after the text, in the middle of the
/// row's height and adding nothing to it. At a place this crate does not
/// know there is no mark.
pub(super) fn row(
    content: Div,
    mark: Option<AnyElement>,
    place: RowCheckPlacement,
    padding: [f32; 4],
    cx: &App,
) -> Div {
    let rtl = LayoutDirection::global(cx).is_rtl();
    let [top, right, bottom, left] = padding;
    // From the middle of the content's room to the row's.
    let down = (bottom - top) / 2.0;
    let row = div()
        .flex_row_dir(cx)
        .w_full()
        .min_w_0()
        .items_center()
        .justify_between();
    match place {
        RowCheckPlacement::Leading { inset, room } => {
            let from = px(inset - if rtl { right } else { left });
            let mark = mark.map(|mark| {
                div()
                    .absolute()
                    .top(px(down))
                    .bottom(px(-down))
                    .map(|m| if rtl { m.right(from) } else { m.left(from) })
                    .flex()
                    .items_center()
                    .child(mark)
            });
            let content = div()
                .flex_row_dir(cx)
                .flex_1()
                .min_w_0()
                .items_center()
                .child(div().flex_none().w(px(room)))
                .child(content);
            row.relative().child(content).children(mark)
        }
        RowCheckPlacement::Trailing => row.child(content).children(mark.map(|mark| {
            div()
                .relative()
                .top(px(down))
                .flex()
                .flex_none()
                .items_center()
                .h_0()
                .child(mark)
        })),
        _ => row.child(content),
    }
}
