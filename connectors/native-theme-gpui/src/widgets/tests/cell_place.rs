//! Where a table's body cell lays an application's content.

use gpui_component::Size;

use super::*;
use crate::widgets::TableParts;

/// A cell 40 high, its padding as component's cell gives it, holds a line of
/// text in its middle and as wide as it is, enabled and disabled; content
/// that asks the whole height still fills it. Without it the text stood at
/// the cell's top.
#[gpui::test]
fn a_cells_text_stands_in_the_middle_of_its_row(cx: &mut TestAppContext) {
    for disabled in [false, true] {
        let mut app = cx.clone();
        let cx = window_with(
            &mut app,
            Some((Preset::KdeBreeze, ThemeContext::light())),
            Box::new(move |_, cx| {
                let parts = TableParts::of(cx, Size::Medium).disabled(disabled);
                let cell = |name: &'static str| {
                    div()
                        .w(px(100.))
                        .h(px(40.))
                        .debug_selector(move || name.into())
                };
                div()
                    .child(cell("text-cell").child(
                        parts.cell(div().debug_selector(|| "text".into()).child("Cell"), false),
                    ))
                    .child(
                        cell("full-cell").child(
                            parts.cell(
                                div()
                                    .size_full()
                                    .debug_selector(|| "full".into())
                                    .child("Cell"),
                                false,
                            ),
                        ),
                    )
                    .into_any_element()
            }),
        );
        let [cell, text] = ["text-cell", "text"].map(|name| bounds(cx, name));
        assert!(
            text.size.height > px(0.) && text.size.height < px(30.),
            "disabled {disabled}: one line, {text:?}"
        );
        let off = f32::from(text.center().y - cell.center().y).abs();
        assert!(
            off <= 0.5,
            "disabled {disabled}: the text {text:?} is {off} off the middle of {cell:?}"
        );
        assert_eq!(text.size.width, cell.size.width, "disabled {disabled}");
        let [cell, full] = ["full-cell", "full"].map(|name| bounds(cx, name));
        assert_eq!(full, cell, "disabled {disabled}: content of the whole cell");
    }
}
