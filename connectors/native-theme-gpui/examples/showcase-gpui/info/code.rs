//! What the Typography page's second `Diff` reports about itself, and what
//! its code editor does beyond its text (showcase-app spec §3.4).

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

/// What the code editor draws for the caret's place and in the popovers
/// `demo_editor::SampleLanguage` answers for, added to its `info`.
pub fn editor_language(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    info.color(claim(
        "bracket pair's outline, foreground at 50%",
        "foreground",
        t.foreground.opacity(0.5),
        "gpui-base/input/base/element.rs:2110",
    ))
    .color(claim(
        "name at the caret where it is read, foreground at 12%",
        "foreground",
        t.foreground.opacity(0.12),
        "gpui-base/input/editor/lsp/document_highlights.rs:249",
    ))
    .color(claim(
        "name at the caret where it is written, foreground at 24%",
        "foreground",
        t.foreground.opacity(0.24),
        "gpui-base/input/editor/lsp/document_highlights.rs:249",
    ))
    .color(claim(
        "popovers' bg",
        "popover",
        t.popover,
        "gpui-component/styled.rs:324",
    ))
    .color(claim(
        "popovers' text",
        "popover_foreground",
        t.popover_foreground,
        "gpui-component/styled.rs:325",
    ))
    // POPOVER_RING_INK, a literal 0.1 (styled.rs).
    .color(claim(
        "popovers' edge ring, at 10%",
        "foreground",
        t.foreground.alpha(0.1),
        "gpui-component/styled.rs:155",
    ))
    .color(claim(
        "signature help's active parameter",
        "blue",
        t.blue,
        "gpui-component/input/popovers/signature_help_popover.rs:79",
    ))
    .color(claim(
        "why a new name is refused",
        "danger",
        t.danger,
        "gpui-component/input/popovers/rename_popover.rs:102",
    ))
    .not_themeable(
        "bracket outline",
        "on by default, around the bracket the caret touches and its partner while the editor has the focus, at half the text's colour, a literal (gpui-base/input/editor/bracket_match.rs, set_match_brackets; gpui-base/input/base/element.rs, layout_bracket_matches)",
    )
    .not_themeable(
        "places of a name",
        "filled at a literal 12% of the text's colour, and 24% where the provider says the name is written (gpui-base/input/editor/lsp/document_highlights.rs, document_highlight_fills)",
    )
    .not_themeable(
        "signature help's active parameter",
        "upstream's blue, which the connector sets from the theme's info colour (native-theme-gpui/colors.rs, assign_base_hues); no theme states a colour for this part (gpui-component/input/popovers/signature_help_popover.rs, SignatureHelpPopover)",
    )
    .instance(
        "places of a name",
        "the names the sample declares by let, each place in the text, the let itself as written (demo_editor::SampleLanguage)",
    )
    .instance(
        "signature help",
        "for the calls of apply; opened by the button under the editor, or by typing the bracket or a comma of one. It has no key of its own (gpui-base/input/editor/lsp/signature_help.rs, ShowSignatureHelp)",
    )
    .instance(
        "rename",
        "for the names the sample declares by let: a small Input in the popover, in the theme's monospace font, opened by the button under the editor. It has no key of its own (gpui-base/input/editor/lsp/rename.rs, RenameProvider; gpui-component/input/popovers/rename_popover.rs, RenamePopover)",
    )
    .instance(
        "several occurrences",
        "EditorState selects the next place of the selected text, or all of them, by the actions SelectNextOccurrence and SelectAllOccurrences, which have no key of their own and which the showcase binds none to: what they add is more carets and more selections, in the caret's and the selection's colours (gpui-base/input/editor/occurrences.rs, SelectNextOccurrence)",
    )
    .instance(
        "snippets",
        "a completion whose text is a snippet selects its first stop, Tab and Shift+Tab going through the rest; the editor paints nothing of its own for a stop but the selection (gpui-base/input/editor/lsp/snippet.rs, move_to_snippet_stop)",
    )
}
