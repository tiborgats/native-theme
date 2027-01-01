//! The Layout page's samples of what gpui-component's own tab bar takes
//! beyond a choice: tabs the user puts in another order.

use gpui::{App, Div, Entity, IntoElement, SharedString, Stateful, Window, div, prelude::*, px};
use gpui_component::{
    ActiveTheme,
    tab::{Tab, TabBar},
};
use native_theme::WidgetState;

use crate::info::{self, InfoExt, InfoRegistry};
use crate::support::{move_item, resolved};

/// The id and debug selector of [`reorder_tab_row`]; each tab is tagged
/// `{REORDER_TABS}-tab-{ix}` for the self-tests.
pub(crate) const REORDER_TABS: &str = "layout-reorder-tabs";

/// The tabs of [`reorder_tab_row`] that can be dragged, in the order the
/// showcase starts in.
pub(crate) const REORDER_TAB_LABELS: [&str; 4] = ["Home", "Notes", "Mail", "Calendar"];

/// The label of its last tab, which is disabled: it starts no drag and
/// takes no drop (tab/tab_bar.rs, `TabBar::on_reorder`).
const REORDER_TAB_DISABLED: &str = "Disabled";

/// What the samples of this module keep.
pub(crate) struct LayoutKit {
    /// The tabs in the order the user put them, and the one shown. The one
    /// shown is kept by its label, as a drag changes its index.
    tab_order: [&'static str; REORDER_TAB_LABELS.len()],
    tab_shown: &'static str,
}

impl LayoutKit {
    pub(crate) fn new() -> Self {
        let [first, ..] = REORDER_TAB_LABELS;
        Self {
            tab_order: REORDER_TAB_LABELS,
            tab_shown: first,
        }
    }

    /// Show the tab at `ix`.
    pub(crate) fn show_tab(&mut self, ix: usize) {
        if let Some(label) = self.tab_order.get(ix) {
            self.tab_shown = label;
        }
    }

    /// Move the tab at `from` to `to`, the index it has once it is taken from
    /// its old place, as `TabBar::on_reorder` gives it.
    pub(crate) fn move_tab(&mut self, (from, to): (usize, usize)) {
        move_item(&mut self.tab_order, from, to);
    }

    /// The tabs in their order and the one shown, for a self-test.
    #[cfg(test)]
    pub(crate) fn tabs(&self) -> ([&'static str; REORDER_TAB_LABELS.len()], &'static str) {
        (self.tab_order, self.tab_shown)
    }
}

/// gpui-component's own `TabBar` whose tabs the user drags into another
/// order (`TabBar::on_reorder`), over `kit`'s tabs; a click hands `on_click`
/// the index of the tab clicked, a drop hands `on_reorder` the index of the
/// tab dragged and the one it takes. Each tab is at least `tab.tab(NONE)`'s
/// stated least width and height. Its label is the Tab's own, in the Tab's
/// own size: the ghost that follows the pointer reads `Tab::label` alone,
/// and a label lettered in `tab.label(NONE)` would be the tab's child.
pub(crate) fn reorder_tab_row(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    kit: &LayoutKit,
    on_click: impl Fn(&usize, &mut Window, &mut App) + 'static,
    on_reorder: impl Fn(&(usize, usize), &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let [min_w, min_h] = resolved(cx).map_or([None; 2], |r| r.tab.tab(WidgetState::NONE).min_size);
    let tabs = kit
        .tab_order
        .into_iter()
        .chain([REORDER_TAB_DISABLED])
        .enumerate()
        .map(|(ix, label)| {
            Tab::new()
                .label(label)
                .disabled(label == REORDER_TAB_DISABLED)
                .when_some(min_w, |tab, w| tab.min_w(px(w)))
                .when_some(min_h, |tab, h| tab.min_h(px(h)))
                .debug_selector(move || format!("{REORDER_TABS}-tab-{ix}"))
        });
    let shown = kit
        .tab_order
        .iter()
        .position(|&label| label == kit.tab_shown)
        .unwrap_or_default();
    let row_info = info::layout_kit::reorder_tab_row(
        cx.theme(),
        &kit.tab_order,
        kit.tab_shown,
        resolved(cx).is_some(),
    );
    div()
        .child(
            TabBar::new(SharedString::from(format!("{REORDER_TABS}-bar")))
                .children(tabs)
                .selected_index(shown)
                .on_click(on_click)
                .on_reorder(move |from, to, window, cx| on_reorder(&(from, to), window, cx)),
        )
        .info(ui, REORDER_TABS, row_info)
        .debug_selector(|| REORDER_TABS.into())
}
