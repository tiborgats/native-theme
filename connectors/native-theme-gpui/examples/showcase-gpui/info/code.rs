//! What the Typography page's second `Diff` reports about itself
//! (showcase-app spec §3.4).

use gpui_component::theme::Theme;

use super::{WidgetInfo, claim, px_text};
use crate::demo_diff::{COLUMN_NOTE_LINE, FULL_WIDTH_NOTE_LINE};

/// The `Diff` with its two sides beside each other, no marker between its
/// hunks and two annotations, in the connector's `widgets::diff_sized` where
/// `sized`. What it paints as the first `Diff` does is left to that one's
/// info, but for the colours both sides' code stands in.
pub fn split_diff(t: &Theme, sized: bool) -> WidgetInfo {
    let mono = t.mono_font_size.as_f32();
    let rem = if sized { 16.0 } else { t.font_size.as_f32() };
    WidgetInfo::new("Diff")
        .variant("side by side, annotated")
        .color(claim(
            "bg",
            "background",
            t.background,
            "gpui-component/diff/mod.rs:1011",
        ))
        // The annotations' text inherits the frame's colour.
        .color(claim(
            "text and annotations' text",
            "foreground",
            t.foreground,
            "gpui-component/diff/mod.rs:1012",
        ))
        .color(claim(
            "edge",
            "border",
            t.border,
            "gpui-component/diff/mod.rs:1015",
        ))
        .color(claim(
            "annotations' bg, at 18%",
            "muted",
            t.muted.opacity(0.18),
            "gpui-component/diff/mod.rs:2496",
        ))
        .color(claim(
            "annotations' rules",
            "border",
            t.border,
            "gpui-component/diff/mod.rs:2495",
        ))
        .color(claim(
            "line between the columns",
            "border",
            t.border,
            "gpui-component/diff/mod.rs:1851",
        ))
        .color(claim(
            "column with no line beside the other's, at 30%",
            "muted",
            t.muted.opacity(0.3),
            "gpui-component/diff/mod.rs:1854",
        ))
        .color(claim(
            "line numbers",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/diff/mod.rs:1789",
        ))
        .color(claim(
            "removed line, at 12%",
            "danger",
            t.danger.opacity(0.12),
            "gpui-component/diff/mod.rs:2105",
        ))
        .color(claim(
            "added line, at 12%",
            "success",
            t.success.opacity(0.12),
            "gpui-component/diff/mod.rs:2107",
        ))
        .config(
            "mono font",
            format!("mono_font_family: {}", t.mono_font_family),
        )
        .config(
            "code size",
            format!(
                "{}px: rem × mono_font_size / 16 (gpui-component/diff/mod.rs, render_diff), at a mono_font_size of {}px and a rem of {}px",
                px_text(rem * mono / 16.0),
                px_text(mono),
                px_text(rem)
            ),
        )
        .not_themeable(
            "alphas",
            "the 18% of an annotation's ground, the 30% of an empty column and the 12% of a changed line are upstream literals over the theme's colours (gpui-component/diff/mod.rs, annotation_elements; gpui-component/diff/mod.rs, render_cell; gpui-component/diff/mod.rs, code_line)",
        )
        .not_themeable(
            "annotations' padding",
            "12px at a rem of 16px on every side, upstream's own, whatever the caller puts inside (gpui-component/diff/mod.rs, annotation_elements)",
        )
        .instance(
            "mode",
            "DiffMode::Split, through DiffState::with_mode: upstream starts in one column (gpui-component/diff/mod.rs, DiffMode)",
        )
        .instance(
            "hunk separator",
            "DiffHunkSeparator::None, set by the showcase: the second hunk follows the first directly. Upstream's default, Metadata, is the first Diff's (gpui-component/diff/mod.rs, DiffHunkSeparator)",
        )
        .instance(
            "annotations",
            format!(
                "two, each under a line of the modified side: the one under line {COLUMN_NOTE_LINE} keeps to that side's column, the one under line {FULL_WIDTH_NOTE_LINE} spans both, through DiffAnnotation::full_width (gpui-component/diff/mod.rs, DiffAnnotation)"
            ),
        )
        .instance(
            "the rest",
            "the file header, the changed words, the selection and the syntax colours are the first Diff's",
        )
}
