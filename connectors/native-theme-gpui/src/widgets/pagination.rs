//! `Pagination`: gpui-component's row of page buttons with the theme's flat
//! buttons, on gpui-base's `PaginationState`, which decides the pages shown
//! (0.8.3 spec, the gpui part, G12).

use std::ops::Range;
use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, StyleRefinement,
    Styled, Window, div, prelude::FluentBuilder as _, px,
};
use gpui_base::{
    LayoutDirection, LogicalStyledExt as _, Pagination as Landmark, PaginationItem, PaginationState,
};
use gpui_component::{ElementExt as _, IconName, StyledExt as _};
use native_theme::ButtonVariant;

use super::Button;
use super::popup::{ChoiceMenu, choice_menu};

/// The most pages the menu of a gap lists, and its greatest height:
/// gpui-component's (`pagination.rs`, `MAX_ELLIPSIS_MENU_PAGES`,
/// `RenderOnce for Pagination`).
const MOST_LISTED: usize = 100;
const MENU_HEIGHT: f32 = 240.0;

/// What a page change does.
type Change = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Page buttons: the previous and the next page, the first, the last and
/// those round the current one, and for each gap a button that lists the
/// pages in it.
///
/// Every button is a flat [`Button`], the current page's checked; so each
/// looks and answers the pointer and the keys as the theme's flat buttons
/// do, and keeps its size hovered, pressed and checked. Without a theme
/// each is gpui-component's ghost button, as in its own `Pagination`.
///
/// `on_change` is told the page asked for, never the current one; the
/// application keeps the current page and gives it back as
/// [`current_page`](Self::current_page).
pub struct Pagination {
    id: ElementId,
    current: usize,
    total: usize,
    visible: usize,
    compact: bool,
    disabled: bool,
    previous: SharedString,
    next: SharedString,
    more: SharedString,
    on_change: Option<Change>,
    style: StyleRefinement,
}

impl Pagination {
    /// A pagination at page 1 of 1.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            current: 1,
            total: 1,
            visible: 5,
            compact: false,
            disabled: false,
            previous: "Previous".into(),
            next: "Next".into(),
            more: "More pages".into(),
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// The page shown, counted from 1; held within the pages there are.
    #[must_use]
    pub fn current_page(mut self, page: usize) -> Self {
        self.current = page;
        self
    }

    /// How many pages there are.
    #[must_use]
    pub fn total_pages(mut self, pages: usize) -> Self {
        self.total = pages;
        self
    }

    /// At most so many page buttons; 5 by default, the least gpui-base lays.
    #[must_use]
    pub fn visible_pages(mut self, pages: usize) -> Self {
        self.visible = pages;
        self
    }

    /// The previous and the next page alone, as icons.
    #[must_use]
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }

    /// Whether it ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The application's words for the previous and the next page, and for
    /// the button of a gap, which a screen reader reads; "Previous", "Next"
    /// and "More pages" by default.
    #[must_use]
    pub fn labels(
        mut self,
        previous: impl Into<SharedString>,
        next: impl Into<SharedString>,
        more: impl Into<SharedString>,
    ) -> Self {
        self.previous = previous.into();
        self.next = next.into();
        self.more = more.into();
        self
    }

    /// What a page asked for does, counted from 1.
    #[must_use]
    pub fn on_change(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }

    /// The button to the previous page where `back`, else to the next.
    fn turn(&self, state: &PaginationState, back: bool, rtl: bool) -> Button {
        let (name, label, page) = if back {
            ("previous", &self.previous, state.previous_page())
        } else {
            ("next", &self.next, state.next_page())
        };
        let icon = if back == rtl {
            IconName::ChevronRight
        } else {
            IconName::ChevronLeft
        };
        let asked = state.clone();
        Button::new((self.id.clone(), name))
            .variant(ButtonVariant::Flat)
            .icon(icon)
            .accessibility_label(label.clone())
            .when(!self.compact, |button| button.label(label.clone()))
            .when(!back, Button::icon_last)
            .disabled(page.is_none())
            .when_some(page, |button, page| {
                button.on_click(move |_, window, cx| asked.request_page(page, window, cx))
            })
    }
}

impl Styled for Pagination {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The pages of the gap `hidden` its menu lists: those nearest to `current`.
fn listed(hidden: Range<usize>, current: usize) -> Range<usize> {
    if hidden.len() <= MOST_LISTED {
        hidden
    } else if hidden.start > current {
        hidden.start..hidden.start.saturating_add(MOST_LISTED)
    } else {
        hidden.end.saturating_sub(MOST_LISTED)..hidden.end
    }
}

/// The button of the gap `hidden` and, open, its menu under it.
fn gap(
    id: ElementId,
    hidden: Range<usize>,
    label: SharedString,
    state: &PaginationState,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let pages = listed(hidden, state.current_page());
    let menu = window.use_keyed_state((id.clone(), "menu"), cx, |_, cx| ChoiceMenu::new(cx));
    if state.is_disabled() && menu.read(cx).is_open() {
        menu.update(cx, |menu, cx| menu.close(window, cx));
    }
    let asked = state.clone();
    let list = choice_menu(
        &menu,
        (id.clone(), "pages").into(),
        false,
        Some(px(MENU_HEIGHT)),
        Rc::new(move |page, window, cx| asked.request_page(page, window, cx)),
        window,
        cx,
    );
    let (control, open) = (menu.read(cx).control.clone(), menu.read(cx).is_open());
    let button = Button::new(id)
        .variant(ButtonVariant::Flat)
        .icon(IconName::Ellipsis)
        .accessibility_label(label)
        .disabled(state.is_disabled())
        // The press that closes the open menu is no press to open it.
        .when(!open, |button| {
            button.on_click(move |_, window, cx| {
                let names = pages.clone().map(|p| format!("{p}").into()).collect();
                menu.update(cx, |menu, cx| {
                    menu.open(names, pages.start, None, window, cx);
                });
            })
        });
    div()
        .flex_none()
        .on_prepaint(move |bounds, _, _| control.set(bounds))
        .child(button)
        .children(list)
}

impl RenderOnce for Pagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let state = PaginationState::new(self.current, self.total)
            .visible_pages(self.visible)
            .disabled(self.disabled);
        let state = match self.on_change.clone() {
            Some(f) => state.on_change(move |page, window, cx| f(page, window, cx)),
            None => state,
        };
        let current = state.current_page();
        let items = if self.compact {
            Vec::new()
        } else {
            state.items()
        };
        let pages: Vec<_> = items
            .into_iter()
            .map(|item| match item {
                PaginationItem::Page(page) => {
                    let asked = state.clone();
                    Button::new((self.id.clone(), format!("{page}")))
                        .variant(ButtonVariant::Flat)
                        .label(format!("{page}"))
                        .toggled(page == current)
                        .disabled(self.disabled)
                        .on_click(move |_, window, cx| asked.request_page(page, window, cx))
                        .into_any_element()
                }
                PaginationItem::Ellipsis(hidden) => {
                    let side = if hidden.start > current {
                        "after"
                    } else {
                        "before"
                    };
                    let id = ElementId::from((self.id.clone(), side));
                    gap(id, hidden, self.more.clone(), &state, window, cx).into_any_element()
                }
            })
            .collect();
        // gpui-component's room round and between the buttons
        // (`pagination.rs`, `RenderOnce for Pagination`).
        Landmark::new(self.id.clone(), state.clone())
            .h_flex()
            .flex_row_dir(cx)
            .px_2()
            .py_2()
            .gap_1()
            .items_center()
            .child(self.turn(&state, true, rtl))
            .children(pages)
            .child(self.turn(&state, false, rtl))
            .refine_style(&self.style)
    }
}
