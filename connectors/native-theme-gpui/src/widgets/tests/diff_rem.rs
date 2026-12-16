//! [`diff_sized`]: a `Diff`'s code at the theme's monospace size (L171).

use gpui_component::diff::{Diff, DiffFile, DiffState};

use super::scene_read::scene_quads;
use super::*;
use crate::widgets::diff_sized;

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

/// A `Diff`'s rows are 1.6 times its code's size: at the window's rem, the
/// interface's font size, lower than the monospace size asks for, and in
/// [`diff_sized`] as high as it does.
#[gpui::test]
fn a_sized_diff_letters_its_code_at_the_monospace_size(cx: &mut TestAppContext) {
    let r = preset_resolved(Preset::KdeBreeze, &ThemeContext::light());
    let applied = cx.update(|cx| {
        gpui_component::init(cx);
        crate::apply(&r, cx)
    });
    assert_eq!(applied, Ok(()), "the theme maps");
    let files = DiffFile::parse(PATCH).expect("the patch parses");
    let asked = r.typography.monospace.size_px * 1.6;
    for sized in [false, true] {
        let files = files.clone();
        let state = cx.update(|cx| cx.new(|cx| DiffState::new(files, cx)));
        let build: Build = Box::new(move |_, _| {
            let diff = Diff::new(&state).h(px(300.));
            if sized {
                diff_sized(diff).into_any_element()
            } else {
                diff.into_any_element()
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
        let added = added_rows(cx);
        assert_eq!(added.len(), 2, "two added rows painted: {added:?}");
        for height in added {
            // A row's box is put on device pixels, half a pixel either way.
            assert_eq!(
                (height - asked).abs() <= 0.5,
                sized,
                "sized {sized}: a row is {height} high, {asked} asked for"
            );
        }
    }
}
