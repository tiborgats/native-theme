//! The page a tab bar stands over ([`TabPage`]), for the keys it answers as
//! a `QTabWidget`'s does (native-theme `TabInteraction::QTabBar`; kde-more.md
//! K936).

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement as _, IntoElement, LayoutId, ParentElement, Pixels, RenderOnce,
    StyleRefinement, Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_component::StyledExt as _;

use super::{TabBar, TabClick, focus_stays_on_selected};
use crate::widgets::ThemeSource;

/// The tab beside `selected` of `total`, the next where `forward`, else the
/// previous, going round at the ends; `None` in a bar of no tabs.
pub(super) fn beside(selected: usize, total: usize, forward: bool) -> Option<usize> {
    let on = if forward {
        selected.checked_add(1)
    } else {
        selected.checked_add(total)?.checked_sub(1)
    };
    on?.checked_rem(total)
}

/// Whether `keystroke` is Ctrl+Tab, and whether it asks for the next tab
/// (`Some(true)`) or, with Shift, for the previous (`Some(false)`).
pub(super) fn control_tab(keystroke: &gpui::Keystroke) -> Option<bool> {
    let modifiers = &keystroke.modifiers;
    let control = modifiers.control && !modifiers.alt && !modifiers.platform && !modifiers.function;
    (control && keystroke.key == "tab").then_some(!modifiers.shift)
}

/// The tab a page's key asked for, and what had the focus then.
struct Asked {
    tab: usize,
    from: FocusHandle,
}

/// The page under a [`TabBar`], the selected tab's, for its keys: under
/// `tab.interaction` `QTabBar` (kde-breeze), with the focus anywhere in it,
/// Ctrl+Tab makes the next tab current and Ctrl+Shift+Tab the previous, by
/// the bar's [`on_click`](TabBar::on_click), going round at the ends, and the
/// focus goes to the first Tab stop of the new page (native-theme
/// `TabInteraction::QTabBar`; kde-more.md K936); a page with no Tab stop
/// holds the focus itself (not measured). A key the page's own content
/// answers stays there, and of a page in a page the inner one answers. An
/// application that does not make the tab asked for current leaves the focus
/// where it was. Under any other rule, and under a disabled bar, it takes no
/// key.
///
/// It paints nothing and lays its children as a `div` does ([`Styled`]);
/// the frame round the pages stays the application's
/// ([`TabPages`](super::TabPages)).
pub struct TabPage {
    id: ElementId,
    selected: usize,
    total: usize,
    disabled: bool,
    on_click: Option<TabClick>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl TabPage {
    /// The page of `bar`'s selected tab, named `id`, the same one for every
    /// tab, as `bar` stands now: made after its tabs, its selected index and
    /// its `on_click` are given.
    #[must_use]
    pub fn of(id: impl Into<ElementId>, bar: &TabBar) -> Self {
        Self {
            id: id.into(),
            selected: bar.selected,
            total: bar.tabs.len(),
            disabled: bar.disabled,
            on_click: bar.on_click.clone(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl Styled for TabPage {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for TabPage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// `content` under the focus handle `holds`, which tells what of the page has
/// the focus (`FocusHandle::contains`) and takes none at a press, as a `div`
/// tracking it would (gpui 0.3.0 `src/elements/div.rs`, `paint_mouse_listeners`).
struct Held {
    content: AnyElement,
    holds: FocusHandle,
}

impl IntoElement for Held {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Held {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.content.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        window.set_focus_handle(&self.holds, cx);
        self.content.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.content.paint(window, cx);
    }
}

/// Moves the focus to the first Tab stop in `page` after `start`, a place in
/// it that is none, which keeps the focus where the page has no other.
fn enter(page: &FocusHandle, start: &FocusHandle, window: &mut Window, cx: &mut App) {
    window.focus(start, cx);
    let mut first = None;
    loop {
        window.focus_next(cx);
        let focused = window.focused(cx).filter(|focused| focused != start);
        let Some(focused) = focused.filter(|focused| first.as_ref() != Some(focused)) else {
            break;
        };
        if page.contains(&focused, window) {
            return;
        }
        first.get_or_insert(focused);
    }
    window.focus(start, cx);
}

impl RenderOnce for TabPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut handle = |name: &'static str| {
            window
                .use_keyed_state((self.id.clone(), name), cx, |_, cx| {
                    cx.focus_handle().tab_stop(false)
                })
                .read(cx)
                .clone()
        };
        let (page, start) = (handle("page"), handle("page-start"));
        let asked =
            window.use_keyed_state((self.id.clone(), "page-asked"), cx, |_, _| None::<Asked>);
        if let Some(Asked { tab, from }) = asked.update(cx, |asked, _| asked.take()) {
            let shown = tab == self.selected;
            let (page, start) = (page.clone(), start.clone());
            // After the frame that draws the new page, among its Tab stops;
            // not where the application gave the focus to something itself.
            window.defer(cx, move |window, cx| {
                if !start.is_focused(window) {
                    return;
                }
                if shown {
                    enter(&page, &start, window, cx);
                } else {
                    window.focus(&from, cx);
                }
            });
        }
        let answers = !self.disabled
            && ThemeSource::of(cx).is_some_and(|ThemeSource::Next(r)| focus_stays_on_selected(r));
        let (selected, total, view) = (self.selected, self.total, window.current_view());
        let on_click = self.on_click.filter(|_| answers);
        let keeps = start.clone();
        let content = div()
            .id(self.id)
            .refine_style(&self.style)
            .when_some(on_click, |page, on_click| {
                page.on_key_down(move |event, window, cx| {
                    let Some(tab) = control_tab(&event.keystroke)
                        .and_then(|forward| beside(selected, total, forward))
                    else {
                        return;
                    };
                    cx.stop_propagation();
                    let Some(from) = window.focused(cx).filter(|_| tab != selected) else {
                        return;
                    };
                    // The old page goes with what has the focus in it.
                    window.focus(&keeps, cx);
                    asked.update(cx, |asked, _| *asked = Some(Asked { tab, from }));
                    cx.notify(view);
                    on_click(&tab, window, cx);
                })
            })
            .child(div().absolute().size(px(0.)).track_focus(&start))
            .children(self.children)
            .into_any_element();
        Held {
            content,
            holds: page,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// K936: Ctrl+Tab goes on from the last tab to the first, Ctrl+Shift+Tab
    /// back from the first to the last; a bar of no tabs has none to go to.
    #[test]
    fn the_tab_beside_goes_round() {
        assert_eq!(beside(0, 3, true), Some(1));
        assert_eq!(beside(2, 3, true), Some(0));
        assert_eq!(beside(1, 3, false), Some(0));
        assert_eq!(beside(0, 3, false), Some(2));
        assert_eq!(beside(0, 1, true), Some(0));
        assert_eq!(beside(0, 0, true), None);
        assert_eq!(beside(0, 0, false), None);
    }
}
