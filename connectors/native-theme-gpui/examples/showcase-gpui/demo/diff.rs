//! The Typography page's second `Diff`: two hunks side by side with no
//! separator between them, and an annotation across both columns beside one
//! in its line's column.

use gpui::{App, Context, Div, Entity, Pixels, Stateful, div, prelude::*};
use gpui_component::{
    ActiveTheme,
    diff::{
        Diff, DiffAnnotation, DiffFile, DiffHunkSeparator, DiffLinePosition, DiffMode, DiffSide,
        DiffState,
    },
};

use crate::info::{self, InfoExt, InfoRegistry};

/// The patch the second `Diff` shows: one Rust file changed in two places,
/// so that one hunk follows another.
pub(crate) const SPLIT_DIFF_SAMPLE: &str = r#"diff --git a/src/scheme.rs b/src/scheme.rs
--- a/src/scheme.rs
+++ b/src/scheme.rs
@@ -1,3 +1,3 @@
 use gpui::App;
-use native_theme::Theme;
+use native_theme::{Scheme, Theme};
 use native_theme_gpui::apply;
@@ -12,5 +12,6 @@
     let theme = Theme::from_system()?;
-    apply(&theme.resolve_current(), cx)?;
+    let shown = theme.resolve_current();
+    apply(&shown, cx)?;
     cx.refresh_windows();
     Ok(())
 }
"#;

/// The file of `SPLIT_DIFF_SAMPLE` as `DiffFile::path` gives it.
pub(crate) const SPLIT_DIFF_PATH: &str = "src/scheme.rs";

/// The lines of `SPLIT_DIFF_SAMPLE`'s modified side the two annotations
/// stand under: the changed `use`, whose annotation keeps to that side's
/// column, and the changed `apply`, whose annotation spans both.
pub(crate) const COLUMN_NOTE_LINE: usize = 2;
pub(crate) const FULL_WIDTH_NOTE_LINE: usize = 14;

/// What the two annotations say, in the order of their lines.
const COLUMN_NOTE: &str = "About this side's line.";
const FULL_WIDTH_NOTE: &str = "About the change as a whole.";

/// The state of the second `Diff`: `SPLIT_DIFF_SAMPLE`, its two sides beside
/// each other.
pub(crate) fn split_diff_state(cx: &mut Context<DiffState>) -> DiffState {
    DiffState::new(DiffFile::parse(SPLIT_DIFF_SAMPLE).unwrap_or_default(), cx)
        .with_mode(DiffMode::Split)
}

/// The second `Diff`'s two annotations.
pub(crate) fn annotations() -> [DiffAnnotation; 2] {
    let at = |line| DiffLinePosition::new(SPLIT_DIFF_PATH, DiffSide::Modified, line);
    [
        DiffAnnotation::line("typography-diff-column-note", at(COLUMN_NOTE_LINE)),
        DiffAnnotation::line("typography-diff-full-note", at(FULL_WIDTH_NOTE_LINE)).full_width(),
    ]
}

/// A `Diff` over `state`, `height` tall, with no marker where a hunk starts
/// and the two [`annotations`], its code at the theme's monospace size
/// (`widgets::diff_sized`).
pub(crate) fn split_diff(
    ui: &Entity<InfoRegistry>,
    cx: &App,
    id: &'static str,
    state: &Entity<DiffState>,
    height: Pixels,
) -> Stateful<Div> {
    let diff = Diff::new(state)
        .hunk_separator(DiffHunkSeparator::None)
        .annotations(annotations())
        .render_annotation(|annotation, _, _| {
            div().child(if annotation.is_full_width() {
                FULL_WIDTH_NOTE
            } else {
                COLUMN_NOTE
            })
        })
        .h(height);
    #[cfg(feature = "widgets")]
    let diff = native_theme_gpui::widgets::diff_sized(diff).into_any_element();
    let sized = cfg!(feature = "widgets");
    diff.info(ui, id, info::code::split_diff(cx.theme(), sized))
        // Code, which reads left to right in either layout direction.
        .text_left()
        .debug_selector(move || id.into())
}
