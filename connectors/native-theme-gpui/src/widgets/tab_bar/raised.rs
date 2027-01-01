//! A tab painted after its neighbours, for one drawn over them
//! (`tab.tab(SELECTED).margin` below zero).

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Styled as _, Window, canvas,
};

/// The place a [`Raised`] tab is handed to as the row paints its tabs, and
/// painted from after them ([`Raise::layer`]).
#[derive(Clone, Default)]
pub(super) struct Raise(Rc<RefCell<Option<AnyElement>>>);

impl Raise {
    /// `tab`, laid out in its own place and painted by the [`layer`](Self::layer).
    pub(super) fn tab(&self, tab: AnyElement) -> Raised {
        Raised {
            tab: Some(tab),
            raise: self.clone(),
        }
    }

    /// The row's child after its tabs, of no size, that paints the raised
    /// one, inside the row's mask as the others are.
    pub(super) fn layer(&self) -> impl IntoElement + use<> {
        let raised = self.0.clone();
        canvas(
            |_, _, _| {},
            move |_, (), window, cx| {
                let tab = raised.borrow_mut().take();
                if let Some(mut tab) = tab {
                    tab.paint(window, cx);
                }
            },
        )
        .absolute()
    }
}

/// See [`Raise::tab`].
pub(super) struct Raised {
    tab: Option<AnyElement>,
    raise: Raise,
}

impl IntoElement for Raised {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl Element for Raised {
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
        let laid = match self.tab.as_mut() {
            Some(tab) => tab.request_layout(window, cx),
            None => window.request_layout(gpui::Style::default(), [], cx),
        };
        (laid, ())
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
        if let Some(tab) = self.tab.as_mut() {
            tab.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        (): &mut (),
        _: &mut Window,
        _: &mut App,
    ) {
        *self.raise.0.borrow_mut() = self.tab.take();
    }
}
