//! A `Diff` of gpui-component lettered at the theme's monospace size.

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, Window, px,
};

/// The rem gpui-component's `Diff` takes the monospace size at: it letters
/// its code `rem * mono_font_size / 16` high (gpui-component
/// `src/diff/mod.rs`, `render_diff`).
const DIFF_REM: f32 = 16.0;

/// `diff`, a `gpui_component::diff::Diff`, its code at the theme's monospace
/// size and its rows 1.6 times that high, whatever the window's rem.
/// gpui-component's `Root` sets the window's rem to the interface's font
/// size, at which the `Diff` alone letters its code a fifth too small under
/// KDE's 10 pt fonts.
///
/// The whole `Diff` is laid out and drawn at a rem of 16 px, so what it sizes
/// in rems, its headers, its line numbers and their buttons, is as large as
/// gpui-component draws it at that size, and so is what an application puts
/// in it (annotations, headers of its own).
pub fn diff_sized(diff: impl IntoElement) -> impl IntoElement {
    RemSized(diff.into_any_element())
}

/// A child laid out, prepainted and painted at a rem of [`DIFF_REM`].
struct RemSized(AnyElement);

impl Element for RemSized {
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
        let id = window.with_rem_size(Some(px(DIFF_REM)), |window| {
            self.0.request_layout(window, cx)
        });
        (id, ())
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
        window.with_rem_size(Some(px(DIFF_REM)), |window| {
            self.0.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        window.with_rem_size(Some(px(DIFF_REM)), |window| self.0.paint(window, cx));
    }
}
