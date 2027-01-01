//! The title of a [`TitleBar`](super::TitleBar) where the theme places it
//! (`window.title_place`).

use gpui::{
    AnyElement, Div, InteractiveElement as _, ParentElement as _, Pixels, Styled as _, div, px,
};
use native_theme::TitleAlign;

/// A bar's title and the children given before and after it.
pub(super) struct Titled {
    pub(super) before: Vec<AnyElement>,
    pub(super) title: AnyElement,
    pub(super) after: Vec<AnyElement>,
    pub(super) place: TitleAlign,
}

/// What stands round the row in the bar: the bar's own padding at the left,
/// and the connector's caption buttons at either edge.
pub(super) struct Edges {
    pub(super) inset: Pixels,
    pub(super) left: Option<AnyElement>,
    pub(super) right: Option<AnyElement>,
}

impl Titled {
    /// The bar's whole content, the leading end at the right where `rtl`:
    /// the title after the children given before it, in the middle of the
    /// bar, or last; the children given after it stand at the trailing end,
    /// before a title at that end. In the middle it gives way where one side
    /// needs more than its half. A title with too little room is cut, or
    /// ends in an ellipsis where its own boxes may shrink (`min_w_0`).
    pub(super) fn row(self, rtl: bool, edges: Edges) -> Div {
        let along = |row: Div| {
            let row = row.flex().h_full().items_center();
            if rtl {
                row.flex_row_reverse()
            } else {
                row.flex_row()
            }
        };
        let group = |children: Vec<AnyElement>| along(div()).flex_shrink_0().children(children);
        let (before, after) = (group(self.before), group(self.after));
        let title = along(div())
            .debug_selector(|| "native-window-title".into())
            .min_w_0()
            .truncate()
            .child(self.title);
        let row = div().flex().flex_row().flex_1().min_w_0().h_full();
        let Edges { inset, left, right } = edges;
        if self.place == TitleAlign::Center {
            let (near, far) = if rtl {
                (after, before)
            } else {
                (before, after)
            };
            let half = || div().flex().flex_row().flex_1().h_full().items_center();
            // The bar's padding as a box: a half's own padding would widen it
            // past the other half.
            let inset_box = div().flex_shrink_0().w(inset);
            return row
                .ml(px(-f32::from(inset)))
                .child(half().child(inset_box).children(left).child(near))
                .child(title)
                .child(half().justify_end().child(far).children(right));
        }
        let middle = along(div()).flex_1().min_w_0().justify_between();
        let middle = if self.place == TitleAlign::End {
            middle
                .child(before)
                .child(along(div()).min_w_0().child(after).child(title))
        } else {
            middle
                .child(along(div()).min_w_0().child(before).child(title))
                .child(after)
        };
        row.children(left).child(middle).children(right)
    }
}
