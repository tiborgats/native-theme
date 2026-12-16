//! L171, the 0.8.3 spec's *Open* 1: a trial, test-only. gpui-component's
//! `Diff` letters its code at `rem * mono_font_size / 16` and sizes its rows,
//! gutter and scroll steps in rems (gpui-component `src/diff/mod.rs`,
//! `render_diff`), so at the window's rem, the theme's body size, a 13 px
//! monospace is drawn smaller. This lays one `Diff` with and without an
//! element that runs its child's three phases at a rem of 16
//! (`Window::with_rem_size`), and prints the row heights it paints.

use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, LayoutId, Pixels,
};
use gpui_component::diff::{Diff, DiffFile, DiffState};

use super::scene_read::scene_quads;
use super::*;

const PATCH: &str = "diff --git a/a.rs b/a.rs
--- a/a.rs
+++ b/a.rs
@@ -1,3 +1,4 @@
 fn one() {}
-fn two() {}
+fn two() -> u8 { 2 }
+fn three() {}
 fn four() {}
";

/// The rem gpui-component's `Diff` divides the monospace size by.
const DIFF_REM: f32 = 16.;

/// `child` laid out, prepainted and painted at a rem of [`DIFF_REM`].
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

/// The heights, in logical pixels, of the added rows the window painted.
fn added_rows(cx: &mut VisualTestContext) -> Vec<f32> {
    cx.update(|window, cx| {
        let fill = gpui_component::ActiveTheme::theme(cx).success.opacity(0.12);
        let scale = window.scale_factor();
        scene_quads(window)
            .into_iter()
            .filter(|q| q.background.as_solid() == Some(fill))
            .map(|q| q.bounds.size.height.0 / scale)
            .collect()
    })
}

#[gpui::test]
fn a_diff_at_a_rem_of_16_letters_its_code_at_the_monospace_size(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(&r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let files = DiffFile::parse(PATCH);
    assert!(files.is_ok(), "the patch parses");
    let files = files.unwrap_or_default();
    let mut rows = Vec::new();
    for wrapped in [false, true] {
        let files = files.clone();
        let state = cx.update(|cx| cx.new(|cx| DiffState::new(files, cx)));
        let build: Build = Box::new(move |_, _| {
            let diff = Diff::new(&state).h(px(300.)).into_any_element();
            if wrapped {
                RemSized(diff).into_any_element()
            } else {
                diff
            }
        });
        // In gpui-component's `Root`, which sets the window's rem to the
        // theme's font size.
        let handle = cx.add_window(move |window, cx| {
            let view = cx.new(|_| Harness { build });
            gpui_component::Root::new(view, window, cx)
        });
        let cx = &mut VisualTestContext::from_window(handle.into(), cx);
        redraw(cx);
        redraw(cx);
        let (rem, mono) = cx.update(|window, cx| {
            (
                f32::from(window.rem_size()),
                f32::from(gpui_component::ActiveTheme::theme(cx).mono_font_size),
            )
        });
        let added = added_rows(cx);
        println!(
            "L171 trial: wrapped {wrapped}: window rem {rem}, mono_font_size {mono}, added rows {added:?}"
        );
        assert_eq!(added.len(), 2, "two added rows painted: {added:?}");
        rows.push(added.first().copied().unwrap_or_default());
    }
    let mono = r.typography.monospace.size_px;
    // A row's box is put on device pixels, half a pixel either way.
    assert!(
        (rows[1] - mono * 1.6).abs() <= 0.5,
        "wrapped, the row is 1.6 times the monospace size, {mono}: {rows:?}"
    );
}
