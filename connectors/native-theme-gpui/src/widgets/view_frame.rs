//! The frame of a view of rows (`list.container`), which gpui-component's
//! `List` and `Tree` draw none of and whose line its `DataTable` draws in a
//! colour of its own.

use gpui::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement as _, IntoElement, ParentElement,
    RenderOnce, StyleRefinement, Styled, Window, div, px,
};
use gpui_component::StyledExt as _;
use native_theme::{ResolvedTheme, WidgetState};

use super::frame::{Fading, padding_inside};
use super::{
    FrameParts, OwnTrigger, PartFrame, RingHomes, ThemeSource, focus_seen, focus_state,
    states_own_focus,
};

const HOME: &str = "list.container";

/// The frame round a list, a table or a tree: `list.container`'s fill, its
/// line and its padding, the line hovered while the pointer is over the view
/// and focused while the view has the focus ([`ViewFrame::of_view`]), each
/// by the fades or the transition the theme states (kde-breeze's: kde-more.md
/// K162, K194); and the focus indicator where the theme states one of its
/// own for it.
///
/// Its children, the view and its scroll bars, lie inside the line and the
/// padding, below one another. gpui-component's `DataTable` draws a line and
/// a focus ring of its own, which `DataTable::bordered` and
/// `FocusableExt::focus_ring` take away.
///
/// Its `Styled` style refines the frame, after the widget's own. Without a
/// native theme, or where the theme states a frame gpui cannot draw
/// ([`PartFrame::new`]), it draws nothing round its children.
pub struct ViewFrame {
    id: ElementId,
    view: Option<FocusHandle>,
    disabled: bool,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ViewFrame {
    /// A frame round no view yet.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            view: None,
            disabled: false,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// The view inside takes the keyboard focus by `handle`: the frame is
    /// drawn focused while it, or a part of it, has the focus.
    #[must_use]
    pub fn of_view(mut self, handle: &FocusHandle) -> Self {
        self.view = Some(handle.clone());
        self
    }

    /// Whether the view is disabled: its frame then follows neither the
    /// pointer nor the focus.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for ViewFrame {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ViewFrame {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// `list.container` of a list, a table or a tree alike.
fn container(r: &ResolvedTheme, state: WidgetState) -> native_theme::PartStyle {
    r.list.container(state)
}

impl RenderOnce for ViewFrame {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focused = self
            .view
            .as_ref()
            .is_some_and(|view| view.contains_focused(window, cx));
        let seen = focus_seen((self.id.clone(), "focus-visible"), focused, window, cx);
        let state = match seen {
            _ if self.disabled => WidgetState::DISABLED,
            Some(by_key) => focus_state(by_key),
            None => WidgetState::NONE,
        };
        let framed = ThemeSource::of(cx).and_then(|ThemeSource::Next(r)| {
            let at = |state| container(r, state);
            let frame = if self.disabled {
                PartFrame::new(&at(state), HOME).ok()?
            } else {
                let parts = FrameParts::pointed(state, at);
                PartFrame::answering((self.id.clone(), "frame"), &parts, HOME)
                    .ok()?
                    .fading(Fading::of(r, state, container))
            };
            let padding = padding_inside(&at(WidgetState::NONE), [0.0; 4], HOME);
            Some((frame, padding))
        });
        let ring = seen.filter(|_| !self.disabled).and_then(|by_key| {
            let theme = ThemeSource::of(cx)?;
            let ThemeSource::Next(r) = theme;
            states_own_focus(r, by_key, container)
                .then(|| theme.ring(by_key, OwnTrigger::KeyboardOnly, container, RingHomes::VIEW))
                .flatten()
        });
        let name = self.id.clone();
        let style = self.style;
        match framed {
            Some((frame, [top, right, bottom, left])) => {
                let frame = frame
                    .flex()
                    .flex_col()
                    .pt(px(top))
                    .pr(px(right))
                    .pb(px(bottom))
                    .pl(px(left))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .debug_selector(move || format!("{name}-frame")),
                    )
                    .children(self.children)
                    .refine_style(&style);
                match ring {
                    Some(ring) => ring.draw(frame, window).into_any_element(),
                    None => frame.into_any_element(),
                }
            }
            None => div()
                .flex()
                .flex_col()
                .children(self.children)
                .refine_style(&style)
                .into_any_element(),
        }
    }
}
