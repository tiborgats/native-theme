//! The Typography page.

use gpui::{Context, IntoElement, ParentElement, Styled, Window, prelude::*, px};
use gpui_component::v_flex;

use crate::app::Showcase;
use crate::demo::{self, DecorationKind, LabelKind, TextSize, TypeRole, WeightKind};
use crate::pages::page_root;
use crate::support::{MARKDOWN_HTML_SAMPLE, MARKDOWN_SAMPLE, h_row, metric, with_gap};
use crate::{
    TYPOGRAPHY_KBD_LABEL, TYPOGRAPHY_LABEL_PLAIN, TYPOGRAPHY_LABEL_SECONDARY,
    TYPOGRAPHY_LABEL_SELECTABLE, TYPOGRAPHY_ROLE_SECTION, TYPOGRAPHY_ROLE_TITLE,
};

/// The Labels above the masked one, as `(id, kind, text)`.
const LABELS: [(&str, LabelKind, &str); 3] = [
    (TYPOGRAPHY_LABEL_PLAIN, LabelKind::Plain, "Regular label"),
    (
        TYPOGRAPHY_LABEL_SECONDARY,
        LabelKind::Secondary("(secondary text)"),
        "Label with secondary",
    ),
    (
        TYPOGRAPHY_LABEL_SELECTABLE,
        LabelKind::Selectable,
        "Selectable label: drag across it to select its text",
    ),
];

/// The Links, as `(id, text, target, disabled)`.
const LINKS: [(&str, &str, &str, bool); 3] = [
    (
        "typography-link-docs",
        "Visit Documentation",
        "https://github.com",
        false,
    ),
    (
        "typography-link-other",
        "Another Link",
        "https://gpui.rs",
        false,
    ),
    (
        "typography-link-disabled",
        "Disabled Link",
        "https://gpui.rs",
        true,
    ),
];

/// The platform's text roles, as `(id, role, text)`: the four the egui
/// showcase's Text page shows, in its order and words.
const TEXT_ROLES: [(&str, TypeRole, &str); 4] = [
    ("typography-role-caption", TypeRole::Caption, "Caption"),
    (
        TYPOGRAPHY_ROLE_SECTION,
        TypeRole::SectionHeading,
        "Section heading",
    ),
    (TYPOGRAPHY_ROLE_TITLE, TypeRole::DialogTitle, "Dialog title"),
    ("typography-role-display", TypeRole::Display, "Display"),
];

/// The weights, as `(id, weight)`.
const WEIGHTS: [(&str, WeightKind); 9] = [
    ("typography-weight-thin", WeightKind::Thin),
    ("typography-weight-extra-light", WeightKind::ExtraLight),
    ("typography-weight-light", WeightKind::Light),
    ("typography-weight-normal", WeightKind::Normal),
    ("typography-weight-medium", WeightKind::Medium),
    ("typography-weight-semibold", WeightKind::Semibold),
    ("typography-weight-bold", WeightKind::Bold),
    ("typography-weight-extra-bold", WeightKind::ExtraBold),
    ("typography-weight-black", WeightKind::Black),
];

/// The sized Labels, as `(id, size, text)`.
const SIZES: [(&str, TextSize, &str); 5] = [
    ("typography-size-xs", TextSize::Xs, "text_xs — Extra Small"),
    ("typography-size-sm", TextSize::Sm, "text_sm — Small"),
    (
        "typography-size-base",
        TextSize::Base,
        "text_base — Base (default)",
    ),
    ("typography-size-lg", TextSize::Lg, "text_lg — Large"),
    ("typography-size-xl", TextSize::Xl, "text_xl — Extra Large"),
];

/// The decorated samples, as `(id, decoration, text)`.
const DECORATIONS: [(&str, DecorationKind, &str); 4] = [
    (
        "typography-decoration-bold",
        DecorationKind::Bold,
        "Bold text",
    ),
    (
        "typography-decoration-underline",
        DecorationKind::Underline,
        "Underlined text",
    ),
    (
        "typography-decoration-strikethrough",
        DecorationKind::Strikethrough,
        "Strikethrough text",
    ),
    (
        "typography-decoration-italic",
        DecorationKind::Italic,
        "Italic text",
    ),
];

/// The Kbds, as `(id, keys)`: samples a Kbd draws, not the showcase's key
/// bindings, each on gpui's `secondary` modifier, the one those bindings
/// take (`app::init`), Ctrl off macOS and Cmd on it.
///
/// `secondary` is resolved with gpui's runtime OS (`demo::kbd`), and
/// `Kbd::format` draws the keystroke by the compile target (gpui-component
/// kbd.rs:152-161); the two agree on every native target.
pub(crate) const KBDS: [(&str, &str); 4] = [
    ("typography-kbd-copy", "secondary-c"),
    ("typography-kbd-paste", "secondary-v"),
    ("typography-kbd-palette", "secondary-shift-p"),
    ("typography-kbd-undo", "secondary-z"),
];

/// The text of the Kbd after the keystrokes, `Kbd::label`'s: a hint that is
/// not a keystroke.
pub(crate) const KBD_LABEL: &str = "Click";

impl Showcase {
    // -----------------------------------------------------------------------
    // Page: Typography
    // -----------------------------------------------------------------------
    pub(crate) fn render_typography_page(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + InteractiveElement {
        let ui = &self.info_ui;
        let widget_gap = metric(cx, native_theme_gpui::geometry::widget_gap);
        // Samples one over another, and side by side, the installed 0.8.0
        // theme's `layout.widget_gap` apart, as the Basic page's typography
        // lines are.
        let column = || with_gap(v_flex(), widget_gap);
        let row = || with_gap(h_row(cx), widget_gap);
        page_root(cx)
            .flex_1()
            .child(demo::heading(ui, cx, "typography-heading-label", "Label"))
            .child(
                column()
                    .children(
                        LABELS.map(|(id, kind, text)| demo::gallery_label(ui, cx, id, kind, text)),
                    )
                    // Only the secret is masked: the words naming it are page
                    // text beside it.
                    .child(
                        row()
                            .items_center()
                            .child(
                                demo::label(
                                    ui,
                                    cx,
                                    "typography-label-masked-caption",
                                    "Masked label:",
                                )
                                .self_start(),
                            )
                            .child(
                                demo::gallery_label(
                                    ui,
                                    cx,
                                    "typography-label-masked",
                                    LabelKind::Masked,
                                    "secret123",
                                )
                                .self_start(),
                            ),
                    ),
            )
            .child(demo::heading(ui, cx, "typography-heading-link", "Link"))
            .child(
                row().children(LINKS.map(|(id, text, href, disabled)| {
                    demo::link(ui, cx, id, text, href, disabled)
                })),
            )
            .child(demo::heading(
                ui,
                cx,
                "typography-heading-roles",
                "Text roles (the theme's typography)",
            ))
            .child(column().children(
                TEXT_ROLES.map(|(id, role, text)| demo::type_line(ui, cx, id, role, text)),
            ))
            .child(demo::heading(
                ui,
                cx,
                "typography-heading-weights",
                "Font Weights (Thin → Black)",
            ))
            .child(
                column()
                    .children(WEIGHTS.map(|(id, weight)| demo::weight_sample(ui, cx, id, weight))),
            )
            .child(demo::heading(
                ui,
                cx,
                "typography-heading-sizes",
                "Font Sizes (XS → XL)",
            ))
            .child(
                column().children(
                    SIZES.map(|(id, size, text)| demo::sized_label(ui, cx, id, size, text)),
                ),
            )
            .child(demo::heading(
                ui,
                cx,
                "typography-heading-decorations",
                "Text Decorations",
            ))
            .child(column().children(DECORATIONS.map(|(id, decoration, text)| {
                demo::decoration_sample(ui, cx, id, decoration, text)
            })))
            .child(demo::heading(
                ui,
                cx,
                "typography-heading-kbd",
                "Kbd (keyboard shortcuts)",
            ))
            .child(
                row()
                    .items_center()
                    .children(
                        KBDS.iter()
                            .filter_map(|&(id, keys)| demo::kbd(ui, cx, id, keys)),
                    )
                    .child(demo::kbd_label(ui, cx, TYPOGRAPHY_KBD_LABEL, KBD_LABEL)),
            )
            .child(demo::heading(
                ui,
                cx,
                "typography-heading-muted-mono",
                "Muted & Monospace Text",
            ))
            .child(
                column()
                    .child(demo::muted_text(
                        ui,
                        cx,
                        "typography-muted",
                        "Muted text (secondary content)",
                    ))
                    .child(demo::mono_text(
                        ui,
                        cx,
                        "typography-mono",
                        "Monospace text (code / technical content)",
                    )),
            )
            .child(demo::heading(
                ui,
                cx,
                "typography-heading-editor",
                "Code editor (Rust)",
            ))
            .child(demo::editor(
                ui,
                cx,
                "typography-editor",
                &self.editor_state,
                px(240.0),
            ))
            .child(row().flex_wrap().children(demo::editor::feature_buttons(
                ui,
                cx,
                &self.editor_state,
            )))
            .child(demo::heading(
                ui,
                cx,
                "typography-heading-diagnosed",
                "Code editor, an unnecessary and a deprecated part (DiagnosticTag)",
            ))
            .child(demo::diagnosed_editor(
                ui,
                cx,
                "typography-diagnosed",
                &self.diagnosed_state,
                px(120.0),
            ))
            .child(demo::heading(
                ui,
                cx,
                "typography-heading-markdown",
                "Markdown",
            ))
            .child(demo::markdown(
                ui,
                cx,
                "typography-markdown",
                MARKDOWN_SAMPLE,
                window.rem_size(),
            ))
            .child(demo::heading(
                ui,
                cx,
                "typography-heading-markdown-html",
                "Markdown with HTML tags",
            ))
            .child(demo::markdown(
                ui,
                cx,
                "typography-markdown-html",
                MARKDOWN_HTML_SAMPLE,
                window.rem_size(),
            ))
            .child(demo::heading(ui, cx, "typography-heading-diff", "Diff"))
            .child(demo::diff(
                ui,
                cx,
                "typography-diff",
                &self.diff_state,
                px(240.0),
            ))
            .child(demo::heading(
                ui,
                cx,
                "typography-heading-diff-split",
                "Diff (side by side, annotated)",
            ))
            .child(demo::diff::split_diff(
                ui,
                cx,
                "typography-diff-split",
                &self.split_diff_state,
                px(320.0),
            ))
    }
}
