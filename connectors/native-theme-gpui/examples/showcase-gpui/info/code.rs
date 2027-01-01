//! What the Typography page's second `Diff` reports about itself, and what
//! its code editor does beyond its text (showcase-app spec §3.4).

use gpui_component::theme::Theme;

use super::{WidgetInfo, claim, px_text};
use crate::demo::diff::{COLUMN_NOTE_LINE, FULL_WIDTH_NOTE_LINE};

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

/// What the editor of tagged diagnostics (`demo::editor::diagnosed_state`)
/// shows, added to its `info`.
pub fn diagnosed(info: WidgetInfo) -> WidgetInfo {
    info.not_themeable(
        "tagged diagnostics",
        "an unnecessary part's text faded by a half and a deprecated one's struck through by a 1px line in the text's colour, literals; a hint with either tag has no wavy underline (gpui-base/input/base/element.rs, diagnostic_highlight_style)",
    )
    .instance(
        "diagnostics",
        "two hints the showcase gives the editor for its text: unused is unnecessary and old_name deprecated, each with its message while the pointer rests on it (demo::editor::DIAGNOSED); an edit of the text clears both (gpui-base/input/editor/diagnostics.rs, DiagnosticSet::reset)",
    )
}

/// What the code editor draws for the caret's place and in the popovers
/// `demo::editor::SampleLanguage` answers for, added to its `info`.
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
    .color(claim(
        "completion",
        "foreground",
        t.foreground,
        "gpui-component/menu/menu_item.rs:155",
    ))
    .color(claim(
        "completion's typed letters",
        "blue",
        t.blue,
        "gpui-component/input/popovers/completion_menu.rs:140",
    ))
    .color(claim(
        "completion's detail",
        "muted_foreground",
        t.muted_foreground,
        "gpui-component/input/popovers/completion_menu.rs:170",
    ))
    .color(claim(
        "selected or hovered completion",
        "accent",
        t.accent,
        "gpui-component/menu/menu_item.rs:168",
    ))
    .color(claim(
        "selected or hovered completion's text",
        "accent_foreground",
        t.accent_foreground,
        "gpui-component/menu/menu_item.rs:169",
    ))
    .color(claim(
        "selected code action",
        "accent",
        t.accent,
        "gpui-component/input/popovers/code_action_menu.rs:120",
    ))
    .color(claim(
        "selected code action's text",
        "accent_foreground",
        t.accent_foreground,
        "gpui-component/input/popovers/code_action_menu.rs:121",
    ))
    .color(claim(
        "hovered code action, accent at 80%",
        "accent",
        t.accent.opacity(0.8),
        "gpui-component/input/popovers/code_action_menu.rs:113",
    ))
    .color(claim(
        "disabled code action",
        "muted_foreground",
        t.muted_foreground,
        "gpui-component/input/popovers/code_action_menu.rs:117",
    ))
    .not_themeable(
        "popovers' edge and shadow",
        "popover_style's ring, a 1px shadow of foreground at a literal 10%, over its two shadow layers; the editor's popovers take no geometry of the theme's (gpui-component/styled.rs, popover_style)",
    )
    .not_themeable(
        "completion menu's width",
        "at most 320px, upstream's default, which the showcase leaves (gpui-base/input/editor/lsp/completions.rs, CompletionMenuOptions)",
    )
    .not_themeable(
        "bracket outline",
        "on by default, around the bracket the caret touches and its partner while the editor has the focus, at half the text's colour, a literal (gpui-base/input/editor/bracket_match.rs, set_match_brackets; gpui-base/input/base/element.rs, layout_bracket_matches)",
    )
    .not_themeable(
        "places of a name",
        "filled at a literal 12% of the text's colour, and 24% where the provider says the name is written (gpui-base/input/editor/lsp/document_highlights.rs, document_highlight_fills)",
    )
    .not_themeable(
        "active parameter and typed letters",
        "upstream's blue, which the connector sets from the theme's info colour (native-theme-gpui/colors.rs, assign_base_hues); no theme states a colour for these parts (gpui-component/input/popovers/signature_help_popover.rs, SignatureHelpPopover; gpui-component/input/popovers/completion_menu.rs, CompletionMenu)",
    )
    .instance(
        "hover popover",
        "for the names the sample declares by let and for four names of native-theme's crates, in Markdown, 150 ms after the pointer rests on one (gpui-base/input/editor/lsp/hover.rs, HoverProvider; gpui-component/input/popovers/hover_popover.rs, HoverPopover)",
    )
    .instance(
        "completion menu",
        "the same names, opened as the letters of one are typed, or by the button under the editor. While one of the four names of native-theme's crates is selected, its description stands in a popover beside the menu; a name the sample declares has none (gpui-component/input/popovers/completion_menu.rs, CompletionMenu)",
    )
    .instance(
        "code action menu",
        "one action for each name the sample declares by let, which puts its value where the name is read; disabled, with the reason after its title, where the name is not read exactly once. Ctrl+. (Cmd+. on macOS) or the button under the editor opens it (gpui-component/input/popovers/code_action_menu.rs, CodeActionMenu)",
    )
    .instance(
        "places of a name",
        "the names the sample declares by let, each place in the text, the let itself as written (demo::editor::SampleLanguage)",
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
        "a completion whose text is a snippet, as apply's here where no ( follows the word, selects its first stop, Tab and Shift+Tab going through the rest; the editor paints nothing of its own for a stop but the selection (gpui-base/input/editor/lsp/snippet.rs, move_to_snippet_stop)",
    )
}
